use hyper::service::{make_service_fn, service_fn};
use hyper::{Body, Method, Request, Response, Server, StatusCode};
use serde::{Deserialize, Serialize};
use std::convert::Infallible;
use std::net::SocketAddr;
use chrono::Utc;

#[derive(Deserialize)]
struct CalcRequest {
    expression: String,
}

#[derive(Serialize)]
struct CalcResponse {
    result: String,
    error: Option<String>,
}

// Calculatrice simple et efficace
struct Calculator;

impl Calculator {
    fn evaluate(expr: &str) -> Result<f64, String> {
        let expr = expr.trim().replace(" ", "");
        if expr.is_empty() {
            return Err("Expression vide".to_string());
        }
        
        Self::parse_expression(&expr)
    }
    
    fn parse_expression(expr: &str) -> Result<f64, String> {
        let chars: Vec<char> = expr.chars().collect();
        
        // Chercher + ou - (plus faible priorité)
        for (i, &ch) in chars.iter().enumerate().rev() {
            if i > 0 && (ch == '+' || ch == '-') {
                let left = &expr[..i];
                let right = &expr[i+1..];
                
                let left_val = Self::parse_expression(left)?;
                let right_val = Self::parse_expression(right)?;
                
                return Ok(match ch {
                    '+' => left_val + right_val,
                    '-' => left_val - right_val,
                    _ => unreachable!(),
                });
            }
        }
        
        // Chercher * ou /
        for (i, &ch) in chars.iter().enumerate().rev() {
            if i > 0 && (ch == '*' || ch == '/') {
                let left = &expr[..i];
                let right = &expr[i+1..];
                
                let left_val = Self::parse_expression(left)?;
                let right_val = Self::parse_expression(right)?;
                
                return Ok(match ch {
                    '*' => left_val * right_val,
                    '/' => {
                        if right_val == 0.0 {
                            return Err("Division par zéro".to_string());
                        }
                        left_val / right_val
                    },
                    _ => unreachable!(),
                });
            }
        }
        
        // Si pas d'opérateur, parser comme nombre
        expr.parse::<f64>().map_err(|_| "Nombre invalide".to_string())
    }
}

async fn handle_request(req: Request<Body>) -> Result<Response<Body>, Infallible> {
    match (req.method(), req.uri().path()) {
        // Servir les fichiers statiques
        (&Method::GET, "/") => {
            Ok(Response::new(Body::from(include_str!("../static/index.html"))))
        }
        (&Method::GET, "/style.css") => {
            let mut response = Response::new(Body::from(include_str!("../static/style.css")));
            response.headers_mut().insert("content-type", "text/css".parse().unwrap());
            Ok(response)
        }
        (&Method::GET, "/script.js") => {
            let mut response = Response::new(Body::from(include_str!("../static/script.js")));
            response.headers_mut().insert("content-type", "application/javascript".parse().unwrap());
            Ok(response)
        }
        
        // API de calcul
        (&Method::POST, "/api/calculate") => {
            let body_bytes = hyper::body::to_bytes(req.into_body()).await.unwrap_or_default();
            
            match serde_json::from_slice::<CalcRequest>(&body_bytes) {
                Ok(calc_req) => {
                    let timestamp = Utc::now().format("%H:%M:%S");
                    
                    // Effectuer le calcul
                    let (result_string, error) = match Calculator::evaluate(&calc_req.expression) {
                        Ok(result) => {
                            // Log de succès
                            println!("📊 [{}] {} = {}", timestamp, calc_req.expression, result);
                            (result.to_string(), None)
                        },
                        Err(error_msg) => {
                            // Log d'erreur
                            println!("❌ [{}] {} -> {}", timestamp, calc_req.expression, error_msg);
                            ("0".to_string(), Some(error_msg))
                        },
                    };
                    
                    // Réponse JSON
                    let response = CalcResponse {
                        result: result_string,
                        error,
                    };
                    
                    let json = serde_json::to_string(&response).unwrap();
                    let mut res = Response::new(Body::from(json));
                    res.headers_mut().insert("content-type", "application/json".parse().unwrap());
                    res.headers_mut().insert("access-control-allow-origin", "*".parse().unwrap());
                    Ok(res)
                }
                Err(_) => {
                    let mut res = Response::new(Body::from("Invalid JSON"));
                    *res.status_mut() = StatusCode::BAD_REQUEST;
                    Ok(res)
                }
            }
        }
        
        // CORS preflight
        (&Method::OPTIONS, "/api/calculate") => {
            let mut res = Response::new(Body::empty());
            res.headers_mut().insert("access-control-allow-origin", "*".parse().unwrap());
            res.headers_mut().insert("access-control-allow-methods", "POST, OPTIONS".parse().unwrap());
            res.headers_mut().insert("access-control-allow-headers", "content-type".parse().unwrap());
            Ok(res)
        }
        
        // 404 pour les autres routes
        _ => {
            let mut res = Response::new(Body::from("Not Found"));
            *res.status_mut() = StatusCode::NOT_FOUND;
            Ok(res)
        }
    }
}

#[tokio::main]
async fn main() {
    let addr = SocketAddr::from(([127, 0, 0, 1], 3030));
    
    let make_svc = make_service_fn(|_conn| {
        async {
            Ok::<_, Infallible>(service_fn(handle_request))
        }
    });
    
    let server = Server::bind(&addr).serve(make_svc);
    
    println!("🚀 Calculatrice démarrée sur http://localhost:3030");
    println!("📊 Logs de calculs activés");
    
    if let Err(e) = server.await {
        eprintln!("❌ Erreur serveur: {}", e);
    }
}
