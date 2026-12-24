use crate::ids::STINKWEED_IMP;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Stinkweed Imp: Flying
// Whenever this creature deals combat damage to a creature, destroy that creature.
// Dredge 5 (If you would draw a card, you may mill five cards instead. If you do, return this card from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(STINKWEED_IMP, "Stinkweed Imp", "{2}{B}", &["Imp"], 1, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    Some(true),
                    DamageRecipient::Creature,
                ),
                vec![],
                Effect::Destroy(Objects::Triggering),
            )
            .with_text(
                "Whenever this creature deals combat damage to a creature, destroy that creature.",
            ),
        )
        .with_ability(Ability::dredge(5))
}
