use crate::helpers::*;
use crate::ids::EXUBERANT_FUSELING;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Exuberant Fuseling: Trample
// This creature gets +1/+0 for each oil counter on it.
// When this creature enters and whenever another creature or artifact you control is put into a graveyard from the battlefield, put an oil counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXUBERANT_FUSELING,
        "Exuberant Fuseling",
        "{R}",
        &["Phyrexian", "Goblin", "Warrior"],
        0,
        1,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: Amount::Quantity {
            of: Objects::This,
            what: Quantity::Counters(oil()),
        },
        toughness: Amount::Fixed(0),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::put_into_graveyard_from(
                    artifact_or_creature().you_control().other(),
                    FilterZone::Battlefield,
                ),
            ]),
            vec![],
            put_counters(Objects::This, oil(), 1),
        )
        .with_text("When this creature enters and whenever another creature or artifact you control is put into a graveyard from the battlefield, put an oil counter on this creature."),
    )
}
