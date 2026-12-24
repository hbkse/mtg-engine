use crate::helpers::*;
use crate::ids::CURIOUS_HOMUNCULUS_VORACIOUS_READER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType::Colorless;

// Curious Homunculus: {T}: Add {C}. Spend this mana only to cast an instant or sorcery spell.
// At the beginning of your upkeep, if there are three or more instant and/or sorcery cards in your graveyard, transform this creature.
// // Voracious Reader: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Instant and sorcery spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    let reader = CardDefinition::creature(
        CURIOUS_HOMUNCULUS_VORACIOUS_READER,
        "Voracious Reader",
        "",
        &["Eldrazi", "Homunculus"],
        3,
        4,
    )
    .with_ability(Ability::prowess())
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: instant_or_sorcery_spell(),
        amount: 1,
        per: None,
    }));
    CardDefinition::creature(
        CURIOUS_HOMUNCULUS_VORACIOUS_READER,
        "Curious Homunculus",
        "{1}{U}",
        &["Homunculus"],
        1,
        1,
    )
    .with_ability(instant_or_sorcery_mana(
        vec![Cost::Tap],
        ManaProduce::Fixed(vec![Colorless]),
    ))
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::AmountAtLeast {
                amount: count(instant_or_sorcery_in_your_graveyard()),
                n: 3,
            },
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("At the beginning of your upkeep, if there are three or more instant and/or sorcery cards in your graveyard, transform this creature."),
    )
    .with_back_face(reader)
}
