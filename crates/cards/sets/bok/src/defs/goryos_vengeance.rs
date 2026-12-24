use crate::helpers::*;
use crate::ids::GORYOS_VENGEANCE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Goryo's Vengeance: Return target legendary creature card from your graveyard to the battlefield. That creature gains haste. Exile it at the beginning of the next end step.
// Splice onto Arcane {2}{B}
pub fn card() -> CardDefinition {
    CardDefinition::instant(GORYOS_VENGEANCE, "Goryo's Vengeance", "{1}{B}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().supertype(Supertype::Legendary),
            )],
            Effect::seq(vec![
                Effect::put_onto_battlefield(Objects::Target(0)).named("entered"),
                // Rule 611.2a: no duration.
                gains_keyword_indefinitely(Objects::named("entered"), Keyword::Haste),
                // Rule 603.7c: that creature.
                at_next_end_step(Effect::exile(Objects::named("entered"))),
            ]),
        )
        .with_ability(Ability::splice_onto_arcane("{2}{B}"))
}
