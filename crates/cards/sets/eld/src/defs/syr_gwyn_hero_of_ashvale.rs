use crate::helpers::*;
use crate::ids::SYR_GWYN_HERO_OF_ASHVALE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Syr Gwyn, Hero of Ashvale: Vigilance, menace
// Whenever an equipped creature you control attacks, you draw a card and you lose 1 life.
// Equipment you control have equip Knight {0}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYR_GWYN_HERO_OF_ASHVALE,
        "Syr Gwyn, Hero of Ashvale",
        "{3}{R}{W}{B}",
        &["Human", "Knight"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control().equipped(true)),
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, mtg_engine_core::effect::PlayerRef::Controller)]),
        )
        .with_text("Whenever an equipped creature you control attacks, you draw a card and you lose 1 life."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Equipment").you_control(),
        ability: Box::new(Ability::EquipQuality {
            cost: cost("{0}"),
            filter: ObjectFilter::permanent().subtype("Knight"),
        }),
    }))
}
