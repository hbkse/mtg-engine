use crate::helpers::*;
use crate::ids::FANATIC_OF_RHONAS;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Fanatic of Rhonas: {T}: Add {G}.
// Ferocious — {T}: Add {G}{G}{G}{G}. Activate only if you control a creature with power 4 or greater.
// Eternalize {2}{G}{G} ({2}{G}{G}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a 4/4 black Zombie Snake Druid with no mana cost. Eternalize only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FANATIC_OF_RHONAS,
        "Fanatic of Rhonas",
        "{1}{G}",
        &["Snake", "Druid"],
        1,
        4,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        condition: Some(ferocious()),
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green; 4])),
        )
    }))
    .with_ability(Ability::eternalize("{2}{G}{G}"))
}
