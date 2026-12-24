use crate::helpers::*;
use crate::ids::ALCHEMISTS_TALENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Alchemist's Talent: (Gain the next level as a sorcery to add its ability.)
// When this Class enters, create two tapped Treasure tokens.
// {1}{R}: Level 2
// Treasures you control have "{T}, Sacrifice this artifact: Add two mana of any one color."
// {4}{R}: Level 3
// Whenever you cast a spell, if mana from a Treasure was spent to cast it, this Class deals damage equal to that spell's mana value to each opponent.
pub fn card() -> CardDefinition {
    let treasures = || ObjectFilter::permanent().subtype("Treasure");
    CardDefinition::class(ALCHEMISTS_TALENT, "Alchemist's Talent", "{3}{R}")
        .with_ability(
            Ability::when_enters(
                Effect::create_tokens(token("blb", token_ids::TREASURE), 2).tokens_tapped(),
            )
            .with_text("When this Class enters, create two tapped Treasure tokens."),
        )
        .class_level(
            2,
            "{1}{R}",
            vec![have(
                treasures().you_control(),
                crate::tokens::sacrifice_for_mana(2),
            )],
        )
        .class_level(
            3,
            "{4}{R}",
            vec![
                Ability::triggered_if(
                    Trigger::you_cast(ObjectFilter::spell()),
                    Condition::AmountAtLeast {
                        amount: Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::ManaFromSourcesSpentToCast(treasures()),
                        },
                        n: 1,
                    },
                    vec![],
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::EachOpponent),
                        amount: that_spells_mana_value(),
                    },
                )
                .with_text("Whenever you cast a spell, if mana from a Treasure was spent to cast it, this Class deals damage equal to that spell's mana value to each opponent."),
            ],
        )
}
