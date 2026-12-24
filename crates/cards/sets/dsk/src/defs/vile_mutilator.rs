use crate::ids::VILE_MUTILATOR;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Vile Mutilator: As an additional cost to cast this spell, sacrifice a creature or enchantment.
// Flying, trample
// When this creature enters, each opponent sacrifices a nontoken enchantment of their choice, then sacrifices a nontoken creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VILE_MUTILATOR,
        "Vile Mutilator",
        "{5}{B}{B}",
        &["Demon"],
        6,
        5,
    )
    .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
        ObjectFilter::creature()
            .with_type(CardType::Enchantment)
            .you_control(),
    )))
    .with_keywords(&[Flying, Trample])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: ObjectFilter::permanent()
                    .with(Predicate::Type(vec![CardType::Enchantment]))
                    .token(false),
                count: Amount::Fixed(1),
            },
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: ObjectFilter::creature().token(false),
                count: Amount::Fixed(1),
            },
        ]))
        .with_text("When this creature enters, each opponent sacrifices a nontoken enchantment of their choice, then sacrifices a nontoken creature of their choice."),
    )
}
