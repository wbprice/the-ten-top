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
            // American (75)
            "James".to_string(), "Emma".to_string(), "Liam".to_string(), "Olivia".to_string(),
            "Noah".to_string(), "Ava".to_string(), "William".to_string(), "Sophia".to_string(),
            "Ethan".to_string(), "Isabella".to_string(), "Mason".to_string(), "Mia".to_string(),
            "Lucas".to_string(), "Charlotte".to_string(), "Logan".to_string(), "Amelia".to_string(),
            "Henry".to_string(), "Harper".to_string(), "Alexander".to_string(), "Evelyn".to_string(),
            "Daniel".to_string(), "Abigail".to_string(), "Jack".to_string(), "Aria".to_string(),
            "Aiden".to_string(), "Scarlett".to_string(), "Luke".to_string(), "Lily".to_string(),
            "Owen".to_string(), "Grace".to_string(), "Caleb".to_string(), "Chloe".to_string(),
            "Nathan".to_string(), "Victoria".to_string(), "Ryan".to_string(), "Stella".to_string(),
            "Adam".to_string(), "Aurora".to_string(), "Thomas".to_string(), "Natalie".to_string(),
            "Gabriel".to_string(), "Isla".to_string(), "Levi".to_string(), "Penelope".to_string(),
            "Isaac".to_string(), "Luna".to_string(), "Elijah".to_string(), "Nora".to_string(),
            "Maxwell".to_string(), "Hazel".to_string(), "Andrew".to_string(), "Violet".to_string(),
            "Samuel".to_string(), "Ruby".to_string(), "Christian".to_string(), "Serenity".to_string(),
            "Benjamin".to_string(), "Savannah".to_string(), "Jonathan".to_string(), "Claire".to_string(),
            "Matthew".to_string(), "Zoey".to_string(), "Joseph".to_string(), "Sophie".to_string(),
            "David".to_string(), "Isabelle".to_string(), "Charles".to_string(), "Elizabeth".to_string(),
            "Kyle".to_string(), "Audrey".to_string(), "Robert".to_string(), "Lillian".to_string(),
            "Connor".to_string(), "Camila".to_string(),             "Kevin".to_string(),
            // Hispanic (25)
            "Diego".to_string(), "Sofia".to_string(), "Carlos".to_string(), "Maria".to_string(),
            "Miguel".to_string(), "Lucia".to_string(), "Juan".to_string(), "Ana".to_string(),
            "Fernando".to_string(), "Carmen".to_string(), "Rafael".to_string(), "Isabel".to_string(),
            "Antonio".to_string(), "Rosa".to_string(), "Luis".to_string(), "Fernanda".to_string(),
            "Pablo".to_string(), "Gabriela".to_string(), "Jorge".to_string(), "Alejandra".to_string(),
            "Hector".to_string(), "Valeria".to_string(), "Andres".to_string(), "Mariana".to_string(),
            "Santiago".to_string(),
            // Japanese (17),
            "Yuki".to_string(), "Kenji".to_string(), "Hana".to_string(), "Sora".to_string(),
            "Aiko".to_string(), "Ren".to_string(), "Mei".to_string(), "Daichi".to_string(),
            "Yuna".to_string(), "Haru".to_string(), "Kaito".to_string(), "Saki".to_string(),
            "Riku".to_string(), "Mio".to_string(), "Sho".to_string(), "Akari".to_string(),
            "Takeshi".to_string(),
            // Arabic (17),
            "Zaid".to_string(), "Layla".to_string(), "Omar".to_string(), "Fatima".to_string(),
            "Hassan".to_string(), "Amina".to_string(), "Karim".to_string(), "Nadia".to_string(),
            "Yusuf".to_string(), "Sara".to_string(), "Ali".to_string(), "Maryam".to_string(),
            "Ibrahim".to_string(), "Lina".to_string(), "Samir".to_string(), "Rania".to_string(),
            "Tariq".to_string(),
            // Hebrew (17),
            "Ari".to_string(), "Noam".to_string(), "Yael".to_string(), "Eitan".to_string(),
            "Shira".to_string(), "Itay".to_string(), "Tamar".to_string(), "Dvir".to_string(),
            "Noa".to_string(), "Yosef".to_string(), "Maya".to_string(), "Aviv".to_string(),
            "Tal".to_string(), "Shani".to_string(), "Gal".to_string(), "Lior".to_string(),
            "Or".to_string(),
            // Indian (17),
            "Ananya".to_string(), "Arjun".to_string(), "Priya".to_string(), "Rohan".to_string(),
            "Kavya".to_string(), "Aditya".to_string(), "Meera".to_string(), "Vikram".to_string(),
            "Aisha".to_string(), "Raj".to_string(), "Deepa".to_string(), "Kiran".to_string(),
            "Sanya".to_string(), "Nikhil".to_string(), "Anita".to_string(), "Ravi".to_string(),
            "Gauri".to_string(),
            // Chinese (16),
            "Wei".to_string(), "Li".to_string(), "Chen".to_string(), "Wang".to_string(),
            "Zhang".to_string(), "Liu".to_string(), "Yang".to_string(), "Huang".to_string(),
            "Zhou".to_string(), "Xu".to_string(), "Sun".to_string(), "Ma".to_string(),
            "Zhu".to_string(), "Lin".to_string(), "Guo".to_string(),             "He".to_string(),
            // Thai (16),
            "Somchai".to_string(), "Malee".to_string(), "Anucha".to_string(), "Nisa".to_string(),
            "Thanawat".to_string(), "Khunying".to_string(), "Pranom".to_string(), "Somsak".to_string(),
            "Wichai".to_string(), "Sirin".to_string(), "Anan".to_string(), "Chomphoe".to_string(),
            "Thiti".to_string(), "Naree".to_string(), "Kamol".to_string(), "Pranee".to_string()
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
