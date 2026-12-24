use crate::helpers::*;
use crate::ids::HEART_PIERCER_MANTICORE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Heart-Piercer Manticore: When this creature enters, you may sacrifice another creature. When you do, this creature deals damage equal to that creature's power to any target.
// Embalm {5}{R} ({5}{R}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Manticore with no mana cost. Embalm only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HEART_PIERCER_MANTICORE, "Heart-Piercer Manticore", "{2}{R}{R}", &["Manticore"], 4, 3)
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: creatures_you_control().other(),
            },
            // The sacrificed creature's power as it last existed (608.2h).
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::any_target()],
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::named("paid"),
                        what: Quantity::Power,
                    },
                }),
            })),
            otherwise: None,
        })
        .with_text("When this creature enters, you may sacrifice another creature. When you do, this creature deals damage equal to that creature's power to any target."),
    ).with_ability(Ability::embalm("{5}{R}"))
}
