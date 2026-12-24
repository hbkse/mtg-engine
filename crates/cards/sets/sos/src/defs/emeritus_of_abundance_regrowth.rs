use crate::ids::EMERITUS_OF_ABUNDANCE_REGROWTH;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Emeritus of Abundance: Vigilance
// This creature enters prepared.
// Whenever this creature attacks, if you control eight or more lands, this creature becomes prepared.
// // Regrowth: Return target card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMERITUS_OF_ABUNDANCE_REGROWTH,
        "Emeritus of Abundance",
        "{2}{G}",
        &["Elf", "Druid"],
        3,
        4,
    )
    .with_keywords(&[Vigilance])
    .with_ability(Ability::enters_prepared())
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::permanent().with_type(Land).you_control()),
                    what: Aggregate::Count,
                },
                n: 8,
            },
            vec![],
            Effect::BecomePrepared(Objects::This),
        )
        .with_text("Whenever this creature attacks, if you control eight or more lands, this creature becomes prepared."),
    )
    .with_prepare_spell(
        CardDefinition::sorcery(EMERITUS_OF_ABUNDANCE_REGROWTH, "Regrowth", "{1}{G}").spell(
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard().you_control())],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
    )
}
