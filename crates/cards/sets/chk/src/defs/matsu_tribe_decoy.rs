use crate::helpers::*;
use crate::ids::MATSU_TRIBE_DECOY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Matsu-Tribe Decoy: {2}{G}: Target creature blocks this creature this turn if able.
// Whenever this creature deals combat damage to a creature, tap that creature and it doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MATSU_TRIBE_DECOY, "Matsu-Tribe Decoy", "{2}{G}", &["Snake", "Warrior"], 1, 3)
.with_ability(
        Ability::activated(
            vec![mana("{2}{G}")],
            vec![TargetSpec::creature()],
            Effect::must_block(Objects::Target(0), Objects::This),
        )
        .with_text("{2}{G}: Target creature blocks this creature this turn if able."),
    )
.with_ability(Ability::triggered(Trigger::deals_damage(ObjectFilter::attached_self(), Some(true), DamageRecipient::Creature), vec![], tap_and_hold_down()).with_text("Whenever this creature deals combat damage to a creature, tap that creature and it doesn't untap during its controller's next untap step."))
}
