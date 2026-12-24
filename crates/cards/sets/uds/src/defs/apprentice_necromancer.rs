use crate::helpers::*;
use crate::ids::APPRENTICE_NECROMANCER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Apprentice Necromancer: {B}, {T}, Sacrifice this creature: Return target creature card from your graveyard to the battlefield. That creature gains haste. At the beginning of the next end step, sacrifice it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(APPRENTICE_NECROMANCER, "Apprentice Necromancer", "{1}{B}", &["Zombie", "Wizard"], 1, 1)
.with_ability(Ability::activated(vec![mana("{B}"), Cost::Tap, Cost::SacrificeThis], vec![TargetSpec::object(creature_card_in_your_graveyard())], Effect::seq(vec![Effect::PutOntoBattlefield { what: Objects::Target(0), owner_controls: false, under: None, attached_to: None, tapped: false, counters: vec![] }.named("returned"), gains_keyword_indefinitely(Objects::named("returned"), Keyword::Haste), at_next_end_step(Effect::sacrifice(Objects::named("returned")))])).with_text("{B}, {T}, Sacrifice this creature: Return target creature card from your graveyard to the battlefield. That creature gains haste. At the beginning of the next end step, sacrifice it."))
}
