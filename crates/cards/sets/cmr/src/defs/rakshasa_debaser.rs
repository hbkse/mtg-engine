use crate::helpers::*;
use crate::ids::RAKSHASA_DEBASER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rakshasa Debaser: Whenever this creature attacks, put target creature card from defending player's graveyard onto the battlefield under your control.
// Encore {6}{B}{B} ({6}{B}{B}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAKSHASA_DEBASER,
        "Rakshasa Debaser",
        "{4}{B}{B}",
        &["Demon"],
        6,
        6,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .controlled_by(ControllerFilter::DefendingPlayer),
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
        .with_text("Whenever this creature attacks, put target creature card from defending player's graveyard onto the battlefield under your control."),
    )
    .with_ability(Ability::encore("{6}{B}{B}"))
}
