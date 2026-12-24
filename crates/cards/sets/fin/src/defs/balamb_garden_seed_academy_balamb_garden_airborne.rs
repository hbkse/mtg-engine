use crate::helpers::*;
use crate::ids::BALAMB_GARDEN_SEED_ACADEMY_BALAMB_GARDEN_AIRBORNE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::{Blue, Green};
use mtg_engine_core::target::ObjectFilter;

// Balamb Garden, SeeD Academy: This land enters tapped.
// {T}: Add {G} or {U}.
// {5}{G}{U}, {T}: Transform this land. This ability costs {1} less to activate for each other Town you control.
// // Balamb Garden, Airborne: Flying
// Whenever Balamb Garden attacks, draw a card.
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::land(
        BALAMB_GARDEN_SEED_ACADEMY_BALAMB_GARDEN_AIRBORNE,
        "Balamb Garden, SeeD Academy",
    )
    .with_subtypes(&["Town"])
    .with_ability(Ability::enters_tapped())
    .with_ability(Ability::tap_for_mana_of_choice(&[Green, Blue]))
    .with_ability(
        Ability::Activated(ActivatedAbility {
            costs_less: Some(count(
                ObjectFilter::permanent()
                    .subtype("Town")
                    .you_control()
                    .other(),
            )),
            ..ActivatedAbility::new(
                vec![mana("{5}{G}{U}"), Cost::Tap],
                vec![],
                Effect::Transform(Objects::This),
            )
        })
        .with_text("{5}{G}{U}, {T}: Transform this land. This ability costs {1} less to activate for each other Town you control."),
    )
    .with_back_face(
        CardDefinition::artifact(
            BALAMB_GARDEN_SEED_ACADEMY_BALAMB_GARDEN_AIRBORNE,
            "Balamb Garden, Airborne",
            "",
        )
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 4)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(Trigger::this_attacks(), vec![], Effect::draw(1))
                .with_text("Whenever Balamb Garden attacks, draw a card."),
        )
        .with_ability(Ability::crew(1)),
    )
}
