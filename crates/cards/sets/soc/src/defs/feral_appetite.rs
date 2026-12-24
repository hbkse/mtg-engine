use crate::helpers::*;
use crate::ids::FERAL_APPETITE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Feral Appetite: Attacking Pests you control get +1/+0 and have deathtouch.
// {1}{G}: Exile target card from a graveyard. If a creature card is exiled this way, create a 1/1 black and green Pest creature token with "When this token dies, you gain 1 life."
pub fn card() -> CardDefinition {
    let attacking_pests = || {
        ObjectFilter::permanent()
            .subtype("Pest")
            .attacking()
            .you_control()
    };
    CardDefinition::enchantment(FERAL_APPETITE, "Feral Appetite", "{2}{G}")
        .with_ability(Ability::anthem(attacking_pests(), 1, 0))
        .with_ability(Ability::grant(attacking_pests(), Keyword::Deathtouch))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{G}")],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("exiled"),
                            filter: ObjectFilter::card_in_exile().with_type(CardType::Creature),
                        },
                        Effect::create_tokens(
                            token(
                                "soc",
                                token_ids::PEST_1_1_BLACK_GREEN_WHEN_THIS_CREATURE_DIES,
                            ),
                            1,
                        ),
                    ),
                ]),
            )
            .with_text("{1}{G}: Exile target card from a graveyard. If a creature card is exiled this way, create a 1/1 black and green Pest creature token with \"When this token dies, you gain 1 life.\""),
        )
}
