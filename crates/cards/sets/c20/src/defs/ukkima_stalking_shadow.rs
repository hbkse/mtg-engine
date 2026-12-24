use crate::helpers::*;
use crate::ids::UKKIMA_STALKING_SHADOW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Ukkima, Stalking Shadow: Partner with Cazur, Ruthless Stalker (When this creature enters, target player may put Cazur into their hand from their library, then shuffle.)
// Ukkima can't be blocked.
// When Ukkima leaves the battlefield, it deals X damage to target player and you gain X life, where X is its power.
pub fn card() -> CardDefinition {
    // Its power as it last existed on the battlefield (ruling; 107.1b:
    // nothing if it's negative).
    let power = || {
        Amount::at_least_zero(Amount::Quantity {
            of: Objects::Triggering,
            what: Quantity::Power,
        })
    };
    CardDefinition::creature(
        UKKIMA_STALKING_SHADOW,
        "Ukkima, Stalking Shadow",
        "{1}{U}{B}",
        &["Whale", "Wolf"],
        2,
        2,
    )
    .legendary()
    .partner_with("Cazur, Ruthless Stalker")
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: power(),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: power(),
                },
            ]),
        )
        .with_text("When Ukkima leaves the battlefield, it deals X damage to target player and you gain X life, where X is its power."),
    )
}
