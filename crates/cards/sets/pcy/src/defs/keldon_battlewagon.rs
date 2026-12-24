use crate::ids::KELDON_BATTLEWAGON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Keldon Battlewagon: Trample
// This creature can't block.
// When this creature attacks, sacrifice it at end of combat.
// Tap an untapped creature you control: This creature gets +X/+0 until end of turn, where X is the power of the creature tapped this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KELDON_BATTLEWAGON, "Keldon Battlewagon", "{5}", &["Juggernaut"], 0, 3)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                // Rule 511.2; rule 400.7: this object only.
                Effect::delayed(
                    DelayedAt::EndOfCombat,
                    Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
                ),
            )
            .with_text("When this creature attacks, sacrifice it at end of combat."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(
                    ObjectFilter::creature().you_control().tapped(false),
                    1,
                )],
                vec![],
                // Rule 608.2h: the power as the ability resolves, or as it
                // last existed if the creature has left.
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Aggregate {
                        over: Objects::PaidForCost,
                        what: Aggregate::TotalPowerAsLastExisted,
                    },
                    toughness: Amount::Fixed(0),
                },
            )
            .with_text("Tap an untapped creature you control: This creature gets +X/+0 until end of turn, where X is the power of the creature tapped this way."),
        )
}
