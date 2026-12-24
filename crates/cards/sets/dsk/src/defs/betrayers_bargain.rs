use crate::helpers::*;
use crate::ids::BETRAYERS_BARGAIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Betrayer's Bargain: As an additional cost to cast this spell, sacrifice a creature or enchantment or pay {2}.
// Betrayer's Bargain deals 5 damage to target creature. If that creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BETRAYERS_BARGAIN, "Betrayer's Bargain", "{1}{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeOrPay {
            filter: ObjectFilter::permanent()
                .any_type(&[CardType::Creature, CardType::Enchantment])
                .you_control(),
            mana: cost("{2}"),
        }))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![Effect::damage(5, 0), exile_instead_of_dying(0)]),
        )
}
