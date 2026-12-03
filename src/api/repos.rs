use anyhow::Result;

use super::BitbucketClient;
use crate::models::{CreateRepositoryRequest, Paginated, Repository, UpdateRepositoryRequest};

/// Server-side filters for [`BitbucketClient::list_repositories_filtered`].
#[derive(Default)]
pub(crate) struct RepoListFilters<'a> {
    pub role: Option<&'a str>,
    pub query: Option<&'a str>,
    pub sort: Option<&'a str>,
    pub page: Option<u32>,
    pub pagelen: Option<u32>,
    /// The `next_cursor` of a previous page; replaces every other filter.
    pub cursor: Option<&'a str>,
}

impl BitbucketClient {
    /// List repositories for a workspace
    pub async fn list_repositories(
        &self,
        workspace: &str,
        page: Option<u32>,
        pagelen: Option<u32>,
    ) -> Result<Paginated<Repository>> {
        self.list_repositories_filtered(
            workspace,
            RepoListFilters {
                page,
                pagelen,
                ..Default::default()
            },
        )
        .await
    }

    /// List repositories for a workspace with optional filters.
    ///
    /// `role` restricts results to repositories where the caller has at least
    /// that role (member, contributor, admin, or owner), `query` is a
    /// Bitbucket query (BBQL) expression passed as the `q` parameter, and
    /// `sort` names a field to sort by (prefix with `-` for descending).
    pub(crate) async fn list_repositories_filtered(
        &self,
        workspace: &str,
        filters: RepoListFilters<'_>,
    ) -> Result<Paginated<Repository>> {
        let params = [
            ("role", filters.role.map(str::to_owned)),
            ("q", filters.query.map(str::to_owned)),
            ("sort", filters.sort.map(str::to_owned)),
            ("page", filters.page.map(|p| p.to_string())),
            ("pagelen", filters.pagelen.map(|len| len.to_string())),
        ];

        let path = format!("/repositories/{}", workspace);
        self.get_listing(&path, &params, filters.cursor).await
    }

    /// Get a specific repository
    pub async fn get_repository(&self, workspace: &str, repo_slug: &str) -> Result<Repository> {
        let path = format!("/repositories/{}/{}", workspace, repo_slug);
        self.get(&path).await
    }

    /// Create a new repository
    pub async fn create_repository(
        &self,
        workspace: &str,
        repo_slug: &str,
        request: &CreateRepositoryRequest,
    ) -> Result<Repository> {
        let path = format!("/repositories/{}/{}", workspace, repo_slug);
        self.put(&path, request).await
    }

    /// Update settings on an existing repository
    pub async fn update_repository(
        &self,
        workspace: &str,
        repo_slug: &str,
        request: &UpdateRepositoryRequest,
    ) -> Result<Repository> {
        let path = format!("/repositories/{}/{}", workspace, repo_slug);
        self.put(&path, request).await
    }

    /// Delete a repository
    pub async fn delete_repository(&self, workspace: &str, repo_slug: &str) -> Result<()> {
        let path = format!("/repositories/{}/{}", workspace, repo_slug);
        self.delete(&path).await
    }

    /// Fork a repository
    pub async fn fork_repository(
        &self,
        workspace: &str,
        repo_slug: &str,
        new_workspace: Option<&str>,
        new_name: Option<&str>,
    ) -> Result<Repository> {
        #[derive(serde::Serialize)]
        struct ForkRequest {
            #[serde(skip_serializing_if = "Option::is_none")]
            workspace: Option<WorkspaceRef>,
            #[serde(skip_serializing_if = "Option::is_none")]
            name: Option<String>,
        }

        #[derive(serde::Serialize)]
        struct WorkspaceRef {
            slug: String,
        }

        let request = ForkRequest {
            workspace: new_workspace.map(|w| WorkspaceRef {
                slug: w.to_string(),
            }),
            name: new_name.map(|n| n.to_string()),
        };

        let path = format!("/repositories/{}/{}/forks", workspace, repo_slug);
        self.post(&path, &request).await
    }

    /// List users watching a repository
    pub async fn list_watchers(
        &self,
        workspace: &str,
        repo_slug: &str,
        pagelen: Option<u32>,
    ) -> Result<Paginated<crate::models::User>> {
        let path = format!("/repositories/{}/{}/watchers", workspace, repo_slug);
        match pagelen {
            Some(len) => {
                let len = len.to_string();
                self.get_with_query(&path, &[("pagelen", len.as_str())])
                    .await
            }
            None => self.get(&path).await,
        }
    }

    /// List forks of a repository
    pub async fn list_forks(
        &self,
        workspace: &str,
        repo_slug: &str,
        pagelen: Option<u32>,
    ) -> Result<Paginated<Repository>> {
        let path = format!("/repositories/{}/{}/forks", workspace, repo_slug);
        match pagelen {
            Some(len) => {
                let len = len.to_string();
                self.get_with_query(&path, &[("pagelen", len.as_str())])
                    .await
            }
            None => self.get(&path).await,
        }
    }
}
