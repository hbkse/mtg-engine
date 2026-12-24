use crate::helpers::*;
use crate::ids::VIGILANT_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Vigilant Drake: Flying
// {2}{U}: Untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VIGILANT_DRAKE, "Vigilant Drake", "{4}{U}", &["Drake"], 3, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::activated(vec![mana("{2}{U}")], vec![], Effect::Untap(Objects::This))
                .with_text("{2}{U}: Untap this creature."),
        )
}
