use crate::helpers::*;
use crate::ids::FREYA_CRESCENT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType::Red};
use mtg_engine_core::target::ObjectFilter;

// Freya Crescent: Jump — During your turn, Freya Crescent has flying.
// {T}: Add {R}. Spend this mana only to cast an Equipment spell or activate an equip ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FREYA_CRESCENT,
        "Freya Crescent",
        "{R}",
        &["Rat", "Knight"],
        1,
        1,
    )
    .legendary()
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
    // Rule 106.6.
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![Red]),
        restriction: Some(ManaRestriction {
            spells: Some(ObjectFilter::spell().subtype("Equipment")),
            equip_abilities: true,
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
}
