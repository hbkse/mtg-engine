use crate::helpers::*;
use crate::ids::ROOTCOIL_CREEPER;
use mtg_engine_core::ability::{Ability, Cost, KeywordAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Rootcoil Creeper: {T}: Add one mana of any color.
// {T}: Add two mana of any one color. Spend this mana only to cast spells from your graveyard.
// {G}{U}, {T}, Exile this creature: Return target card with flashback you own from exile to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROOTCOIL_CREEPER,
        "Rootcoil Creeper",
        "{G}{U}",
        &["Plant", "Horror"],
        2,
        2,
    )
    .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Choice {
            options: ANY_COLOR.to_vec(),
            count: 2,
        },
        restriction: Some(ManaRestriction {
            spells: Some(ObjectFilter::spell().cast_from(FilterZone::Graveyard).you_own()),
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{G}{U}"), Cost::Tap, Cost::ExileThis],
            vec![TargetSpec::object(
                ObjectFilter::card_in_exile()
                    .you_own()
                    .with_keyword_ability(KeywordAbility::Flashback, true),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{G}{U}, {T}, Exile this creature: Return target card with flashback you own from exile to your hand."),
    )
}
