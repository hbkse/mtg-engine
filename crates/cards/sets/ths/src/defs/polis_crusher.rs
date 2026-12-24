use crate::ids::POLIS_CRUSHER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Polis Crusher: Trample, protection from enchantments
// {4}{R}{G}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)
// Whenever this creature deals combat damage to a player, if this creature is monstrous, destroy target enchantment that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(POLIS_CRUSHER, "Polis Crusher", "{2}{R}{G}", &["Cyclops"], 4, 4)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Enchantment),
        ))
        .with_ability(Ability::monstrosity(3, "{4}{R}{G}"))
        .with_ability(
            Ability::triggered_if(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::permanent().monstrous(true),
                },
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .controlled_by(ControllerFilter::TriggeringPlayer),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("Whenever this creature deals combat damage to a player, if this creature is monstrous, destroy target enchantment that player controls."),
        )
}
