use crate::ids::WAY_OF_THE_WARLORD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Way of the Warlord: When Way of the Warlord enters, empower Jace 5. Planeswalkers you control have "[−4]: This planeswalker deals 2 damage to up to one target creature or planeswalker and 2 damage to target player."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WAY_OF_THE_WARLORD, "Way of the Warlord", "{2}{R}")
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::empower_jace(5))
                .with_text("When Way of the Warlord enters, empower Jace 5."),
        )
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Planeswalker)
                .you_control(),
            ability: Box::new(
                Ability::loyalty(
                    -4,
                    vec![
                        TargetSpec::creature_or_planeswalker().optional(),
                        TargetSpec::player().separate_word(),
                    ],
                    Effect::damage_at_once(Objects::This, vec![(DamageTo::Target(0), Amount::Fixed(2)), (DamageTo::Target(1), Amount::Fixed(2))]),
                )
                .with_text("[−4]: This planeswalker deals 2 damage to up to one target creature or planeswalker and 2 damage to target player."),
            ),
        }))
}
