use crate::helpers::*;
use crate::ids::ROK_TAHK_BUDDING_SCIENTIST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Rok-Tahk, Budding Scientist: Creatures you control have "{T}: Add {G}{G}."
// When Rok-Tahk enters, create Murf, a legendary 0/1 green Ooze Slug creature token with indestructible.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROK_TAHK_BUDDING_SCIENTIST,
        "Rok-Tahk, Budding Scientist",
        "{4}{G}{G}",
        &["Brikar", "Scientist"],
        5,
        5,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control(),
        ability: Box::new(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green, ManaType::Green])),
        )),
    }))
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("trk", token_ids::MURF), 1))
            .with_text("When Rok-Tahk enters, create Murf, a legendary 0/1 green Ooze Slug creature token with indestructible."),
    )
}
