use crate::helpers::*;
use crate::ids::SPRINGHEART_NANTUKO;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Springheart Nantuko: Bestow {1}{G}
// Enchanted creature gets +1/+1.
// Landfall — Whenever a land you control enters, you may pay {1}{G} if this permanent is attached to a creature you control. If you do, create a token that's a copy of that creature. If you didn't create a token this way, create a 1/1 green Insect creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPRINGHEART_NANTUKO,
        "Springheart Nantuko",
        "{1}{G}",
        &["Insect", "Monk"],
        1,
        1,
    )
    .also_type(CardType::Enchantment)
    .bestow("{1}{G}")
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::seq(vec![
                Effect::when(
                    Condition::Matches {
                        what: Objects::Attached,
                        filter: creatures_you_control(),
                    },
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Mana {
                            mana: cost("{1}{G}"),
                            life: 0,
                        },
                        then: Some(Box::new(
                            token_copy(Objects::Attached, Default::default()).named("copied"),
                        )),
                        otherwise: None,
                    },
                ),
                Effect::when(
                    Condition::Not(Box::new(Condition::AmountAtLeast {
                        amount: Amount::named("copied"),
                        n: 1,
                    })),
                    Effect::create_tokens(token("mh3", token_ids::INSECT_1_1_GREEN), 1),
                ),
            ]),
        )
        .with_text("Landfall — Whenever a land you control enters, you may pay {1}{G} if this permanent is attached to a creature you control. If you do, create a token that's a copy of that creature. If you didn't create a token this way, create a 1/1 green Insect creature token."),
    )
}
