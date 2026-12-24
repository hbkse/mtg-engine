use crate::helpers::*;
use crate::ids::SLICER_HIRED_MUSCLE_SLICER_HIGH_SPEED_ANTAGONIST;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Slicer, Hired Muscle: More Than Meets the Eye {2}{R} (You may cast this card converted for {2}{R}.)
// Double strike, haste
// At the beginning of each opponent's upkeep, you may have that player gain control of Slicer until end of turn. If you do, untap Slicer, goad it, and it can't be sacrificed this turn. If you don't, convert it.
// Slicer, High-Speed Antagonist: Living metal (During your turn, this Vehicle is also a creature.)
// First strike, haste
// Whenever Slicer deals combat damage to a player, convert it at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLICER_HIRED_MUSCLE_SLICER_HIGH_SPEED_ANTAGONIST,
        "Slicer, Hired Muscle",
        "{4}{R}",
        &["Robot"],
        3,
        4,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(Ability::more_than_meets_the_eye("{2}{R}"))
    .with_keywords(&[Keyword::DoubleStrike, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Opponent),
            vec![],
            Effect::seq(vec![
                Effect::Optional {
                    effect: Box::new(
                        Effect::GainControl {
                            what: Objects::This,
                            player: PlayerRef::Triggering,
                            until_end_of_turn: true,
                        }
                        .named("lent"),
                    ),
                },
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::named("lent"),
                        filter: ObjectFilter::in_zone(FilterZone::Any),
                    },
                    Effect::seq(vec![
                        Effect::Untap(Objects::This),
                        Effect::goad(Objects::This),
                        Effect::restrict(Objects::This, Restriction::CantBeSacrificed),
                    ]),
                    Effect::Convert(Objects::This),
                ),
            ]),
        )
        .with_text("At the beginning of each opponent's upkeep, you may have that player gain control of Slicer until end of turn. If you do, untap Slicer, goad it, and it can't be sacrificed this turn. If you don't, convert it."),
    )
    .with_back_face(
        CardDefinition::artifact(
            SLICER_HIRED_MUSCLE_SLICER_HIGH_SPEED_ANTAGONIST,
            "Slicer, High-Speed Antagonist",
            "",
        )
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 2)
        .with_color_indicator(&[Color::Red])
        .with_ability(Ability::living_metal())
        .with_keywords(&[Keyword::FirstStrike, Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::delayed(DelayedAt::EndOfCombat, Effect::Convert(Objects::This)),
            )
            .with_text("Whenever Slicer deals combat damage to a player, convert it at end of combat."),
        ),
    )
}
