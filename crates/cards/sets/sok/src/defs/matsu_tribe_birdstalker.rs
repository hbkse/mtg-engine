use crate::helpers::*;
use crate::ids::MATSU_TRIBE_BIRDSTALKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Matsu-Tribe Birdstalker: Whenever this creature deals combat damage to a creature, tap that creature and it doesn't untap during its controller's next untap step.
// {G}: This creature gains reach until end of turn. (It can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MATSU_TRIBE_BIRDSTALKER, "Matsu-Tribe Birdstalker", "{2}{G}{G}", &["Snake", "Warrior", "Archer"], 2, 2)
.with_ability(Ability::triggered(Trigger::deals_damage(ObjectFilter::attached_self(), Some(true), DamageRecipient::Creature), vec![], tap_and_hold_down()).with_text("Whenever this creature deals combat damage to a creature, tap that creature and it doesn't untap during its controller's next untap step."))
.with_ability(
        Ability::activated(
            vec![mana("{G}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Reach),
        )
        .with_text("{G}: This creature gains reach until end of turn. (It can block creatures with flying.)"),
    )
}
