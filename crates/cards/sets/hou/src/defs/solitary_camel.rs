use crate::helpers::*;
use crate::ids::SOLITARY_CAMEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Solitary Camel: This creature has lifelink as long as you control a Desert or there is a Desert card in your graveyard. (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOLITARY_CAMEL, "Solitary Camel", "{2}{W}", &["Camel"], 3, 2)
        .with_ability(Ability::as_long_as(
            Condition::Any(vec![
                control_at_least(ObjectFilter::permanent().subtype("Desert"), 1),
                Condition::AmountAtLeast {
                    amount: count(
                        ObjectFilter::card_in_graveyard()
                            .you_own()
                            .subtype("Desert"),
                    ),
                    n: 1,
                },
            ]),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Lifelink)),
            },
        ))
}
