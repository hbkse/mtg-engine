use crate::helpers::*;
use crate::ids::WOODLAND_WEAVEMASTER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Woodland Weavemaster: Vigilance
// Whenever another Elf you control enters, this creature gets +1/+1 until end of turn.
// {T}: Add X mana of any one color, where X is this creature's power. Spend this mana only to cast Elf spells and activate abilities of Elf sources.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOODLAND_WEAVEMASTER,
        "Woodland Weavemaster",
        "{1}{G}",
        &["Elf", "Druid"],
        1,
        2,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .you_control()
                    .subtype("Elf")
                    .other(),
            ),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text(
            "Whenever another Elf you control enters, this creature gets +1/+1 until end of turn.",
        ),
    )
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::ChoiceCounted {
            options: all_colors(),
            count: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
        },
        restriction: Some(ManaRestriction {
            spells: Some(ObjectFilter::spell().subtype("Elf")),
            abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any).subtype("Elf")),
            other_costs: false,
            equip_abilities: false,
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
}
