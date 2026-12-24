use crate::helpers::creatures_you_control;
use crate::ids::ROWAN_KENRITH;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rowan Kenrith: +2: During target player's next turn, each creature that player controls attacks if able.
// −2: Rowan Kenrith deals 3 damage to each tapped creature target player controls.
// −8: Target player gets an emblem with "Whenever you activate an ability that isn't a mana ability, copy it. You may choose new targets for the copy."
// Partner with Will Kenrith
// Rowan Kenrith can be your commander.
pub fn card() -> CardDefinition {
    // "Rowan Kenrith can be your commander" chooses a Commander deck's
    // commander (rule 903.3a): it does nothing in this game.
    CardDefinition::planeswalker(ROWAN_KENRITH, "Rowan Kenrith", "{4}{R}{R}", "Rowan", 4).legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![TargetSpec::player()],
            // Rules 611.2c / 508.1d: a rule for that player's next turn, so
            // creatures they get during it must attack too.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::DuringNextTurn(PlayerRef::Target(0)),
                effect: Box::new(Effect::player_gets(
                    PlayerRef::Target(0),
                    StaticAbility::Restriction {
                        filter: creatures_you_control(),
                        restriction: Restriction::AttacksEachCombatIfAble,
                    },
                )),
            },
        )
        .with_text("+2: During target player's next turn, each creature that player controls attacks if able."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::player()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(
                    ObjectFilter::creature()
                        .tapped(true)
                        .controlled_by_target(0),
                ),
                amount: Amount::Fixed(3),
            },
        )
        .with_text("−2: Rowan Kenrith deals 3 damage to each tapped creature target player controls."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![TargetSpec::player()],
            Effect::CreateEmblem {
                player: PlayerRef::Target(0),
                abilities: vec![Ability::triggered(
                    Trigger::activates_ability(Who::You, false),
                    vec![],
                    Effect::CopyAbility {
                        target: Objects::TriggeringOther,
                    },
                )
                .with_text("Whenever you activate an ability that isn't a mana ability, copy it. You may choose new targets for the copy.")],
            },
        )
        .with_text("−8: Target player gets an emblem with \"Whenever you activate an ability that isn't a mana ability, copy it. You may choose new targets for the copy.\""),
    )
    // Rule 702.124j.
    .partner_with("Will Kenrith")
}
