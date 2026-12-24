use crate::helpers::*;
use crate::ids::THE_SUPER_HERO_CIVIL_WAR;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::{TargetSpec, Together};

// The Super Hero Civil War: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Gain control of up to two target creatures with total mana value 6 or less for as long as this Saga remains on the battlefield.
// II — Creatures you control get +1/+1 and gain vigilance until end of turn.
// III — Target creature you control fights up to one other target creature.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        THE_SUPER_HERO_CIVIL_WAR,
        "The Super Hero Civil War",
        "{3}{R}{W}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![TargetSpec::creature()
                .up_to(Amount::Fixed(2))
                .together(Together::TotalManaValueAtMost(Amount::Fixed(6)))],
            // Rule 611.2b: the control lasts while the Saga remains.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::SourceRemainsOnBattlefield,
                effect: Box::new(Effect::GainControl {
                    what: Objects::EachTarget,
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("I — Gain control of up to two target creatures with total mana value 6 or less for as long as this Saga remains on the battlefield."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![],
            Effect::seq(vec![
                pump_team(1, 1),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Vigilance),
            ]),
        )
        .with_text("II — Creatures you control get +1/+1 and gain vigilance until end of turn."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            // One object can't be chosen twice for one instance of
            // "target" (rule 115.3): the second is another creature.
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::creature().optional(),
            ],
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        )
        .with_text("III — Target creature you control fights up to one other target creature."),
    )
}
