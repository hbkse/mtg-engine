use crate::ids::DIMIR_CHARM;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dimir Charm: Choose one —
// • Counter target sorcery spell.
// • Destroy target creature with power 2 or less.
// • Look at the top three cards of target player's library. Put one back and the rest into that player's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DIMIR_CHARM, "Dimir Charm", "{U}{B}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::spell().with_type(CardType::Sorcery),
            )],
            Effect::counter(0),
        ),
        (
            vec![TargetSpec::object(ObjectFilter::creature().max_power(2))],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::player()],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryOf {
                    of: PlayerRef::Target(0),
                    count: 3,
                },
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::TopOfLibrary,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
        ),
    ])
}
