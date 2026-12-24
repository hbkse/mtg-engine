use crate::ids::NOBLE_VESTIGE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Noble Vestige: Flying
// {T}: Prevent the next 1 damage that would be dealt to target player or planeswalker this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NOBLE_VESTIGE, "Noble Vestige", "{2}{W}", &["Spirit"], 1, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::player_or_planeswalker()],
                Effect::prevent_next_damage_to_target(0, Amount::Fixed(1)),
            )
            .with_text("{T}: Prevent the next 1 damage that would be dealt to target player or planeswalker this turn."),
        )
}
