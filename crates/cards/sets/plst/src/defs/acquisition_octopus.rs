use crate::ids::ACQUISITION_OCTOPUS;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Acquisition Octopus: Whenever this creature or equipped creature deals combat damage to a player, draw a card.
// Reconfigure {2} ({2}: Attach to target creature you control; or unattach from a creature. Reconfigure only as a sorcery. While attached, this isn't a creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACQUISITION_OCTOPUS,
        "Acquisition Octopus",
        "{2}{U}",
        &["Equipment", "Octopus"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::permanent()
                    .any_of(vec![ObjectFilter::attached_self(), ObjectFilter::attached()]),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever this creature or equipped creature deals combat damage to a player, draw a card."),
    )
    .with_reconfigure("{2}")
}
