use crate::helpers::*;
use crate::ids::WHISPERER_OF_THE_WILDS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Whisperer of the Wilds: {T}: Add {G}.
// Ferocious — {T}: Add {G}{G}. Activate only if you control a creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHISPERER_OF_THE_WILDS,
        "Whisperer of the Wilds",
        "{1}{G}",
        &["Human", "Shaman"],
        0,
        2,
    )
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::add_mana(ManaType::Green),
    ))
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        condition: Some(ferocious()),
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green, ManaType::Green])),
        )
    }))
}
