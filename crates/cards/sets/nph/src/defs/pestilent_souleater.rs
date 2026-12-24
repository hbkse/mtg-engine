use crate::helpers::*;
use crate::ids::PESTILENT_SOULEATER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Pestilent Souleater: {B/P}: This creature gains infect until end of turn. ({B/P} can be paid with either {B} or 2 life. A creature with infect deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PESTILENT_SOULEATER,
        "Pestilent Souleater",
        "{5}",
        &["Phyrexian", "Insect"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{B/P}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Infect),
        )
        .with_text("{B/P}: This creature gains infect until end of turn. ({B/P} can be paid with either {B} or 2 life. A creature with infect deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)"),
    )
}
