use crate::helpers::*;
use crate::ids::LEGIONS_LANDING_ADANTO_THE_FIRST_FORT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Legion's Landing: When Legion's Landing enters, create a 1/1 white Vampire creature token with lifelink.
// When you attack with three or more creatures, transform Legion's Landing.
// // Adanto, the First Fort: (Transforms from Legion's Landing.)
// {T}: Add {W}.
// {2}{W}, {T}: Create a 1/1 white Vampire creature token with lifelink.
pub fn card() -> CardDefinition {
    let vampire = || Effect::create_tokens(token("xln", token_ids::VAMPIRE_1_1_WHITE), 1);
    CardDefinition::enchantment(
        LEGIONS_LANDING_ADANTO_THE_FIRST_FORT,
        "Legion's Landing",
        "{W}",
    )
    .legendary()
    .with_ability(Ability::when_enters(vampire()).with_text(
        "When Legion's Landing enters, create a 1/1 white Vampire creature token with lifelink.",
    ))
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 3),
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("When you attack with three or more creatures, transform Legion's Landing."),
    )
    .with_back_face(
        CardDefinition::land(
            LEGIONS_LANDING_ADANTO_THE_FIRST_FORT,
            "Adanto, the First Fort",
        )
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_ability(
            Ability::activated(vec![mana("{2}{W}"), Cost::Tap], vec![], vampire())
                .with_text("{2}{W}, {T}: Create a 1/1 white Vampire creature token with lifelink."),
        ),
    )
}
