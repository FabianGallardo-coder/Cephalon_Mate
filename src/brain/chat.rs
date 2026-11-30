//! Chat simple con Ollama (`/api/chat`, sin streaming ni tools).
//!
//! P05 del `PLAN_EJECUCION.md`: bloquea mientras el modelo responde.

use serde::{Deserialize, Serialize};

use super::tools::ToolCall;

/// Mensaje de una conversación, en el formato de la API de Ollama.
///
/// Incluye los campos opcionales del protocolo de tools: `tool_calls` en
/// mensajes del asistente y `tool_name` en respuestas de tools.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_name: Option<String>,
}

impl ChatMessage {
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".into(),
            content: content.into(),
            tool_calls: None,
            tool_name: None,
        }
    }

    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: "assistant".into(),
            content: content.into(),
            tool_calls: None,
            tool_name: None,
        }
    }

    /// Mensaje del asistente que pide ejecutar tools (contenido vacío).
    pub fn assistant_tools(calls: Vec<ToolCall>) -> Self {
        Self {
            role: "assistant".into(),
            content: String::new(),
            tool_calls: Some(calls),
            tool_name: None,
        }
    }

    /// Resultado devuelto a una tool (`role: "tool"`).
    pub fn tool_result(tool_name: &str, content: impl Into<String>) -> Self {
        Self {
            role: "tool".into(),
            content: content.into(),
            tool_calls: None,
            tool_name: Some(tool_name.into()),
        }
    }
}

/// Opciones de generación (`options` del body de `/api/chat`).
///
/// Se usan para bajar la temperatura cuando la respuesta se apoya en datos
/// verificados: con `temperature` baja el modelo cita los nombres y las
/// probabilidades tal como aparecen, en vez de recortarlos o inventarlos.
#[derive(Debug, Serialize, Default, Clone, Copy)]
pub struct GenOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
}

/// Cuerpo del request a `/api/chat`.
#[derive(Serialize)]
pub(super) struct ChatRequest<'a> {
    pub model: &'a str,
    pub messages: &'a [ChatMessage],
    pub stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<&'a [super::tools::ToolDef]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<GenOptions>,
}

/// Respuesta de `/api/chat` (solo leemos `message.content`).
#[derive(Debug, Deserialize)]
pub(super) struct ChatResponse {
    #[serde(default)]
    pub message: Option<ChatMsg>,
    #[serde(default)]
    pub done: bool,
}

#[derive(Debug, Deserialize)]
pub(super) struct ChatMsg {
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub tool_calls: Vec<super::tools::ToolCall>,
}

/// Mensaje emitido por el stream de `/api/chat` (NDJSON, uno por línea).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamMsg {
    /// Fragmento de texto del modelo.
    Token(String),
    /// El modelo pidió ejecutar una tool (etiqueta para la línea verde).
    Tool(String),
    /// El modelo terminó la respuesta.
    Done,
    /// Error de red o de parseo durante el stream.
    Error(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_in_ollama_format() {
        let m = ChatMessage::user("hola");
        let v = serde_json::to_value(&m).unwrap();
        assert_eq!(v["role"], "user");
        assert_eq!(v["content"], "hola");
    }

    #[test]
    fn assistant_roundtrip() {
        let m = ChatMessage::assistant("¡Hola Tenno!");
        let back: ChatMessage = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        assert_eq!(back.role, "assistant");
        assert_eq!(back.content, "¡Hola Tenno!");
    }

    /// Con datos verificados se manda `options.temperature` baja para que el
    /// modelo cite nombres y probabilidades sin recortarlos ni inventarlos.
    #[test]
    fn request_carries_temperature_when_set() {
        let messages = [ChatMessage::user("¿qué mods van en Nova?")];
        let body = ChatRequest {
            model: "cehalon-ordis",
            messages: &messages,
            stream: true,
            tools: None,
            options: Some(GenOptions {
                temperature: Some(0.2),
            }),
        };
        let v = serde_json::to_value(&body).unwrap();
        // 0.2_f32 se serializa con su imprecisión binaria: comparamos con margen.
        let temp = v["options"]["temperature"].as_f64().expect("temperature numérica");
        assert!((temp - 0.2).abs() < 1e-6, "temperature = {temp}");
    }

    /// Sin opciones no se serializa el campo (Ollama usa la del Modelfile).
    #[test]
    fn request_omits_options_when_none() {
        let messages = [ChatMessage::user("hola")];
        let body = ChatRequest {
            model: "cehalon-ordis",
            messages: &messages,
            stream: true,
            tools: None,
            options: None,
        };
        let v = serde_json::to_value(&body).unwrap();
        assert!(v.get("options").is_none(), "no debe mandar options vacío");
    }
}
