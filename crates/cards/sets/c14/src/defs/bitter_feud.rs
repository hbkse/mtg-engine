use crate::ids::BITTER_FEUD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Bitter Feud: As this enchantment enters, choose two players.
// If a source controlled by one of the chosen players would deal damage to the other chosen player or a permanent that player controls, that source deals double that damage to that player or permanent instead.
pub fn card() -> CardDefinition {
    // Two players: the two chosen are both of them. The enters choice still
    // records that they were chosen (607.2d), so a permanent that became a copy
    // of this without entering as one does nothing.
    let source = || ObjectFilter::in_zone(FilterZone::Any);
    let doubles = |source: ObjectFilter, to: ObjectFilter, to_player: Who| {
        Ability::as_long_as(
            Condition::SamePlayer(PlayerRef::ChosenPlayer, PlayerRef::ChosenPlayer),
            StaticAbility::Replace {
                event: ProposedEvent::damage_dealt(source, Some(to), Some(to_player)),
                instead: Instead::Double,
            },
        )
    };
    CardDefinition::enchantment(BITTER_FEUD, "Bitter Feud", "{4}{R}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Opponent))
        .with_ability(doubles(
            source().you_control(),
            ObjectFilter::permanent().opponent_controls(),
            Who::Opponent,
        ))
        .with_ability(doubles(
            source().opponent_controls(),
            ObjectFilter::permanent().you_control(),
            Who::You,
        ))
}
