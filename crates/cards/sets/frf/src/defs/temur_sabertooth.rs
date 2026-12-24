use crate::helpers::*;
use crate::ids::TEMUR_SABERTOOTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Temur Sabertooth: {1}{G}: You may return another creature you control to its owner's hand. If you do, this creature gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TEMUR_SABERTOOTH, "Temur Sabertooth", "{2}{G}{G}", &["Cat"], 4, 3)
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![],
            Effect::when(
                Condition::AmountAtLeast { amount: count(creatures_you_control().other()), n: 1 },
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::choose_objects(PlayerRef::Controller, creatures_you_control().other(), 1).named("chosen"),
                        Effect::ReturnToHand(Objects::named("chosen")),
                        Effect::gain_keyword(Objects::This, Keyword::Indestructible),
                    ])),
                },
            ),
        )
        .with_text("{1}{G}: You may return another creature you control to its owner's hand. If you do, this creature gains indestructible until end of turn."),
    )
}
