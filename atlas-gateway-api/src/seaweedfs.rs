use reqwest::{multipart, Client};
use serde::Deserialize;

#[derive(Deserialize)]
struct AssignResponse {
    pub fid: String,
    pub url: String,
    pub public_url: String,
    pub count: i64,
}

#[derive(Clone)]
pub struct SeaweedFsClient {
    master_url: String,
    client: Client,
}

impl SeaweedFsClient {
    pub fn new(master_url: String) -> Self {
        Self {
            master_url,
            client: Client::new(),
        }
    }

    /// Uploads a file buffer to SeaweedFS and returns the file URL/fid.
    pub async fn upload_file(
        &self,
        filename: String,
        content_type: String,
        data: Vec<u8>,
    ) -> Result<String, String> {
        // 1. Assign a file id
        let assign_url = format!("{}/dir/assign", self.master_url);
        let assign_res = self
            .client
            .get(&assign_url)
            .send()
            .await
            .map_err(|e| format!("Failed to connect to SeaweedFS master: {}", e))?;

        if !assign_res.status().is_success() {
            return Err("SeaweedFS assign failed".to_string());
        }

        let assign_data: AssignResponse = assign_res
            .json()
            .await
            .map_err(|e| format!("Failed to parse assign response: {}", e))?;

        // 2. Upload to volume server
        let volume_url = format!("http://{}/{}", assign_data.url, assign_data.fid);
        
        let part = multipart::Part::bytes(data)
            .file_name(filename)
            .mime_str(&content_type)
            .map_err(|e| format!("Invalid mime type: {}", e))?;
            
        let form = multipart::Form::new().part("file", part);

        let upload_res = self
            .client
            .post(&volume_url)
            .multipart(form)
            .send()
            .await
            .map_err(|e| format!("Upload to volume server failed: {}", e))?;

        if !upload_res.status().is_success() {
            return Err("SeaweedFS volume upload failed".to_string());
        }

        // Return the public URL or FID
        let final_url = format!("http://{}/{}", assign_data.public_url, assign_data.fid);
        Ok(final_url)
    }
}
