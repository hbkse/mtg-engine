use crate::helpers::*;
use crate::ids::MATSU_TRIBE_SNIPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Matsu-Tribe Sniper: {T}: This creature deals 1 damage to target creature with flying.
// Whenever this creature deals damage to a creature, tap that creature and it doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MATSU_TRIBE_SNIPER, "Matsu-Tribe Sniper", "{1}{G}", &["Snake", "Warrior", "Archer"], 1, 1)
.with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Flying),
            )],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to target creature with flying."),
    )
.with_ability(Ability::triggered(Trigger::deals_damage(ObjectFilter::attached_self(), None, DamageRecipient::Creature), vec![], tap_and_hold_down()).with_text("Whenever this creature deals damage to a creature, tap that creature and it doesn't untap during its controller's next untap step."))
}
