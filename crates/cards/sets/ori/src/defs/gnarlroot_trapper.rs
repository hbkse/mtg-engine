use crate::helpers::*;
use crate::ids::GNARLROOT_TRAPPER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Deathtouch};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{ManaRestriction, ManaType::Green};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gnarlroot Trapper: {T}, Pay 1 life: Add {G}. Spend this mana only to cast an Elf creature spell.
// {T}: Target attacking Elf you control gains deathtouch until end of turn. (Any amount of damage it deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GNARLROOT_TRAPPER,
        "Gnarlroot Trapper",
        "{B}",
        &["Elf", "Druid"],
        1,
        1,
    )
    .with_ability(mana_ability(
        vec![Cost::Tap, Cost::PayLife(1)],
        Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![Green]),
            // Rule 106.6.
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with_type(Creature).subtype("Elf")),
                abilities_of: None,
                other_costs: false,
                equip_abilities: false,
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        },
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .attacking()
                    .subtype("Elf")
                    .you_control(),
            )],
            Effect::gain_keyword(Objects::Target(0), Deathtouch),
        )
        .with_text("{T}: Target attacking Elf you control gains deathtouch until end of turn."),
    )
}
