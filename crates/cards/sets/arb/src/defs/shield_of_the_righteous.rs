use crate::ids::SHIELD_OF_THE_RIGHTEOUS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Shield of the Righteous: Equipped creature gets +0/+2 and has vigilance.
// Whenever equipped creature blocks a creature, that creature doesn't untap during its controller's next untap step.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(
        SHIELD_OF_THE_RIGHTEOUS,
        "Shield of the Righteous",
        "{W}{U}",
        "{2}",
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached(),
                each_creature: true,
                blocked: None,
            },
            vec![],
            Effect::doesnt_untap_during_next_untap_step(Objects::Triggering, None),
        )
        .with_text("Whenever equipped creature blocks a creature, that creature doesn't untap during its controller's next untap step."),
    )
}
