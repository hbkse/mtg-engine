use crate::ids::FERROPEDE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Ferropede: This creature can't be blocked.
// Whenever this creature deals combat damage to a player, you may remove a counter from target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FERROPEDE, "Ferropede", "{3}", &["Insect"], 1, 1)
.also_type(CardType::Artifact)
.with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
.with_ability(Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![TargetSpec::permanent()], Effect::Optional {
                effect: Box::new(Effect::RemoveCountersOfAnyKind {
                    from: Objects::Target(0),
                    count: Amount::Fixed(1),
                }),
            }).with_text("Whenever this creature deals combat damage to a player, you may remove a counter from target permanent."))
}
