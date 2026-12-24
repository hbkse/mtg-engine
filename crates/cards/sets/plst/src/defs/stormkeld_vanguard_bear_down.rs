use crate::ids::STORMKELD_VANGUARD_BEAR_DOWN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stormkeld Vanguard: This creature can't be blocked by creatures with power 2 or less.
// // Bear Down: Destroy target artifact or enchantment. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMKELD_VANGUARD_BEAR_DOWN,
        "Stormkeld Vanguard",
        "{4}{G}{G}",
        &["Giant", "Warrior"],
        6,
        7,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
    }))
    .with_adventure(
        CardDefinition::sorcery(STORMKELD_VANGUARD_BEAR_DOWN, "Bear Down", "{1}{G}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Artifact, CardType::Enchantment]),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
    )
}
