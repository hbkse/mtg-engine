use crate::helpers::*;
use crate::ids::KASHI_TRIBE_REAVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Kashi-Tribe Reaver: Whenever this creature deals combat damage to a creature, tap that creature and it doesn't untap during its controller's next untap step.
// {1}{G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KASHI_TRIBE_REAVER, "Kashi-Tribe Reaver", "{3}{G}", &["Snake", "Warrior"], 3, 2)
.with_ability(Ability::triggered(Trigger::deals_damage(ObjectFilter::attached_self(), Some(true), DamageRecipient::Creature), vec![], tap_and_hold_down()).with_text("Whenever this creature deals combat damage to a creature, tap that creature and it doesn't untap during its controller's next untap step."))
.with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{1}{G}: Regenerate this creature."),
    )
}
