use crate::helpers::*;
use crate::ids::SIDEQUEST_PLAY_BLITZBALL_WORLD_CHAMPION_CELESTIAL_WEAPON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Sidequest: Play Blitzball: At the beginning of combat on your turn, target creature you control gets +2/+0 until end of turn.
// At the end of combat on your turn, if a player was dealt 6 or more combat damage this turn, transform this enchantment, then attach it to a creature you control.
// // World Champion, Celestial Weapon: Double Overdrive — Equipped creature gets +2/+0 and has double strike.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        SIDEQUEST_PLAY_BLITZBALL_WORLD_CHAMPION_CELESTIAL_WEAPON,
        "Sidequest: Play Blitzball",
        "{2}{R}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature().you_control()],
            Effect::pump(0, 2, 0),
        )
        .with_text("At the beginning of combat on your turn, target creature you control gets +2/+0 until end of turn."),
    )
    .with_ability(
        // Rule 603.4: an intervening "if"; the total dealt to one player.
        Ability::triggered_if(
            Trigger::step_begins(Step::EndOfCombat, Who::You),
            Condition::ForAnyPlayer {
                players: PlayerRef::EachPlayer,
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::SumEvents {
                        event: EventFilter::new(EventKind::DamageDealt)
                            .with(EventPredicate::Combat(true))
                            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                        window: Window::ThisTurn,
                    },
                    n: 6,
                }),
            },
            vec![],
            Effect::seq(vec![
                Effect::Transform(Objects::This),
                Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 1).named("chosen"),
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::named("chosen"),
                },
            ]),
        )
        .with_text("At the end of combat on your turn, if a player was dealt 6 or more combat damage this turn, transform this enchantment, then attach it to a creature you control."),
    )
    .with_back_face(
        CardDefinition::artifact(
            SIDEQUEST_PLAY_BLITZBALL_WORLD_CHAMPION_CELESTIAL_WEAPON,
            "World Champion, Celestial Weapon",
            "",
        )
        .with_subtypes(&["Equipment"])
        .legendary()
        .with_color_indicator(&[Color::Red])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::DoubleStrike))
        .with_ability(Ability::equip("{3}")),
    )
}
