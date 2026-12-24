use crate::helpers::*;
use crate::ids::JOYFUL_STORMSCULPTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Convoke, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Joyful Stormsculptor: When this creature enters, create two 1/1 blue and red Elemental creature tokens.
// Whenever you cast a spell that has convoke, this creature deals 1 damage to each opponent and each battle they protect.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JOYFUL_STORMSCULPTOR,
        "Joyful Stormsculptor",
        "{3}{U}{R}",
        &["Human", "Shaman"],
        2,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("mom", token_ids::ELEMENTAL_1_1_BLUE_RED),
            2,
        ))
        .with_text("When this creature enters, create two 1/1 blue and red Elemental creature tokens."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_keyword(Convoke)),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Players(PlayerRef::EachOpponent),
                    DamageTo::Each(
                        ObjectFilter::permanent()
                            .with_type(CardType::Battle)
                            .protected_by(ControllerFilter::Opponent),
                    ),
                ]),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever you cast a spell that has convoke, this creature deals 1 damage to each opponent and each battle they protect."),
    )
}
