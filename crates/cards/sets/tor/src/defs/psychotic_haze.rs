use crate::helpers::*;
use crate::ids::PSYCHOTIC_HAZE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Psychotic Haze: Psychotic Haze deals 1 damage to each creature and each player.
// Madness {1}{B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(PSYCHOTIC_HAZE, "Psychotic Haze", "{2}{B}{B}")
        .spell(
            vec![],
            damage_each_creature_and_player(ObjectFilter::creature(), 1),
        )
        .with_ability(Ability::madness("{1}{B}"))
}
