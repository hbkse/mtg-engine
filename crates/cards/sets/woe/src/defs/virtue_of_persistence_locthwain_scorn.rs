use crate::ids::VIRTUE_OF_PERSISTENCE_LOCTHWAIN_SCORN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Virtue of Persistence: At the beginning of your upkeep, put target creature card from a graveyard onto the battlefield under your control.
// // Locthwain Scorn: Target creature gets -3/-3 until end of turn. You gain 2 life. (Then exile this card. You may cast the enchantment later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        VIRTUE_OF_PERSISTENCE_LOCTHWAIN_SCORN,
        "Virtue of Persistence",
        "{5}{B}{B}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::You),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .for_any_player(),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: Some(PlayerRef::Controller),
                attached_to: None,
            },
        )
        .with_text("At the beginning of your upkeep, put target creature card from a graveyard onto the battlefield under your control."),
    )
    .with_adventure(
        CardDefinition::sorcery(
            VIRTUE_OF_PERSISTENCE_LOCTHWAIN_SCORN,
            "Locthwain Scorn",
            "{1}{B}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![Effect::pump(0, -3, -3), Effect::gain_life(2)]),
        ),
    )
}
