use crate::helpers::*;
use crate::ids::THEORETICAL_NECROMANCER;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Theoretical Necromancer: {3}{B}, Exile this card from your graveyard: Return another target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THEORETICAL_NECROMANCER,
        "Theoretical Necromancer",
        "{2}{B}",
        &["Vampire", "Warlock"],
        4,
        1,
    )
    .with_ability(
        from_graveyard(
            vec![mana("{3}{B}"), Cost::ExileThis],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .you_control()
                    .other(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
            false,
        )
        .with_text("{3}{B}, Exile this card from your graveyard: Return another target creature card from your graveyard to your hand."),
    )
}
