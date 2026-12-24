use crate::helpers::*;
use crate::ids::GREMLIN_INFESTATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Gremlin Infestation: Enchant artifact
// At the beginning of your end step, this Aura deals 2 damage to enchanted artifact's controller.
// When enchanted artifact is put into a graveyard, create a 2/2 red Gremlin creature token.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GREMLIN_INFESTATION,
        "Gremlin Infestation",
        "{3}{R}",
        ObjectFilter::permanent().with_type(CardType::Artifact),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOfAttached),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("At the beginning of your end step, this Aura deals 2 damage to enchanted artifact's controller."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(ObjectFilter::attached(), FilterZone::Battlefield),
            vec![],
            Effect::create_tokens(token("aer", token_ids::GREMLIN_2_2_RED), 1),
        )
        .with_text("When enchanted artifact is put into a graveyard, create a 2/2 red Gremlin creature token."),
    )
}
