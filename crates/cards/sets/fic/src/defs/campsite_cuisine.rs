use crate::helpers::*;
use crate::ids::CAMPSITE_CUISINE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Campsite Cuisine: Whenever this enchantment or a legendary creature you control enters, create a Food token.
// Whenever you attack, you may sacrifice X Foods. When you do, up to X target attacking creatures each get +3/+3 and gain trample and indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CAMPSITE_CUISINE, "Campsite Cuisine", "{1}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    creatures_you_control().supertype(Supertype::Legendary),
                ])),
                vec![],
                create_food(),
            )
            .with_text("Whenever this enchantment or a legendary creature you control enters, create a Food token."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![],
                Effect::seq(vec![
                    // X is how many you choose (none is the choice not to).
                    Effect::choose_any_number(
                        PlayerRef::Controller,
                        ObjectFilter::permanent().subtype("Food").you_control(),
                    )
                    .named("chosen"),
                    Effect::sacrifice(Objects::named("chosen")).named("sacrificed"),
                    // Rule 603.12: "when you do".
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("sacrificed"),
                            n: 1,
                        },
                        Effect::ReflexiveTrigger {
                            targets: vec![
                                TargetSpec::object(ObjectFilter::creature().attacking())
                                    .up_to(Amount::named("sacrificed")),
                            ],
                            effect: Box::new(Effect::seq(vec![
                                Effect::pump(Objects::EachTarget, 3, 3),
                                Effect::gain_keyword(Objects::EachTarget, Keyword::Trample),
                                Effect::gain_keyword(
                                    Objects::EachTarget,
                                    Keyword::Indestructible,
                                ),
                            ])),
                        },
                    ),
                ]),
            )
            .with_text("Whenever you attack, you may sacrifice X Foods. When you do, up to X target attacking creatures each get +3/+3 and gain trample and indestructible until end of turn."),
        )
}
