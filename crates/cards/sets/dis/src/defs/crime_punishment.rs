use crate::ids::CRIME_PUNISHMENT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Crime // Punishment
// Crime ({3}{W}{B}, Sorcery): Put target creature or enchantment card from an opponent's graveyard onto the battlefield under your control.
// Punishment ({X}{B}{G}, Sorcery): Destroy each artifact, creature, and enchantment with mana value X.
pub fn card() -> CardDefinition {
    let id = CRIME_PUNISHMENT;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Crime", "{3}{W}{B}").spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .owned_by(ControllerFilter::Opponent)
                    .any_type(&[CardType::Creature, CardType::Enchantment]),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: Some(PlayerRef::Controller),
                attached_to: None,
            },
        ),
        CardDefinition::sorcery(id, "Punishment", "{X}{B}{G}").spell(
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent()
                    .any_type(&[
                        CardType::Artifact,
                        CardType::Creature,
                        CardType::Enchantment,
                    ])
                    .mana_value_amount(Amount::X),
            )),
        ),
    )
}
