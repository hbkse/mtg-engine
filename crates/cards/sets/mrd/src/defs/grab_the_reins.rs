use crate::ids::GRAB_THE_REINS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Aggregate;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Grab the Reins: Choose one —
// • Until end of turn, you gain control of target creature and it gains haste.
// • Sacrifice a creature. Grab the Reins deals damage equal to that creature's power to any target.
// Entwine {2}{R} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(GRAB_THE_REINS, "Grab the Reins", "{3}{R}")
        .with_ability(Ability::entwine("{2}{R}"))
        .modal(vec![
            (
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    },
                    Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                ]),
            ),
            (
                vec![TargetSpec::any_target()],
                Effect::seq(vec![
                    Effect::PlayerSacrifices {
                        player: PlayerRef::Controller,
                        filter: ObjectFilter::creature(),
                        count: Amount::Fixed(1),
                    }
                    .named("sacrificed"),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Aggregate {
                            over: Objects::named("sacrificed"),
                            what: Aggregate::TotalPowerAsLastExisted,
                        },
                    },
                ]),
            ),
        ])
}
