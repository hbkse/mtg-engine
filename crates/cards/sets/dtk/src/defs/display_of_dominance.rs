use crate::ids::DISPLAY_OF_DOMINANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Display of Dominance: Choose one —
// • Destroy target blue or black noncreature permanent.
// • Permanents you control can't be the targets of blue or black spells your opponents control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISPLAY_OF_DOMINANCE, "Display of Dominance", "{1}{G}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .not_type(CardType::Creature)
                    .color(Color::Blue)
                    .color(Color::Black),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![],
            // Rule 611.2c: a rules change covering permanents that arrive later.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::CantBeTargeted {
                filter: ObjectFilter::permanent().you_control(),
                spells: Some(
                    ObjectFilter::spell()
                        .color(Color::Blue)
                        .color(Color::Black)
                        .opponent_controls(),
                ),
                abilities: None,
            })]),
        ),
    ])
}
