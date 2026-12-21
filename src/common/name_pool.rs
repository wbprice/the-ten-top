use bevy::prelude::*;
use std::collections::{HashSet, HashMap};
use rand::seq::SliceRandom;

#[derive(Resource, Debug, Clone)]
pub struct NamePool {
    available_names: Vec<String>,
    active_names: HashSet<String>,
    entity_to_name: HashMap<Entity, String>,
}

impl Default for NamePool {
    fn default() -> Self {
        Self::new()
    }
}

impl NamePool {
    pub fn new() -> Self {
        let mut names = vec![
            // American (~70%)
            "James".to_string(), "Emma".to_string(), "Liam".to_string(), "Olivia".to_string(),
            "Noah".to_string(), "Ava".to_string(), "William".to_string(), "Sophia".to_string(),
            "Ethan".to_string(), "Isabella".to_string(), "Mason".to_string(), "Mia".to_string(),
            "Lucas".to_string(), "Charlotte".to_string(), "Logan".to_string(), "Amelia".to_string(),
            
            // Diverse (~30%) - Japanese, Arabic, Hebrew, Indian
            "Yuki".to_string(),    // Japanese
            "Zaid".to_string(),    // Arabic
            "Ari".to_string(),     // Hebrew
            "Ananya".to_string(),  // Indian
            "Kenji".to_string(),   // Japanese
            "Layla".to_string(),   // Arabic
            "Noam".to_string(),    // Hebrew
            "Arjun".to_string(),   // Indian
        ];

        // Shuffle to ensure distribution isn't predictable by index
        let mut rng = rand::thread_rng();
        names.shuffle(&mut rng);

        Self {
            available_names: names,
            active_names: HashSet::new(),
            entity_to_name: HashMap::new(),
        }
    }

    pub fn get_unique_name(&mut self, entity: Entity) -> Option<String> {
        let name = self.available_names.pop()?;
        self.active_names.insert(name.clone());
        self.entity_to_name.insert(entity, name.clone());
        Some(name)
    }

    pub fn return_name(&mut self, entity: Entity) {
        if let Some(name) = self.entity_to_name.remove(&entity) {
            if self.active_names.remove(&name) {
                self.available_names.push(name);
            }
        }
    }
}
