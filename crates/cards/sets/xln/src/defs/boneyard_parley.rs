use crate::ids::BONEYARD_PARLEY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Boneyard Parley: Exile up to five target creature cards from graveyards. An opponent separates those cards into two piles. Put all cards from the pile of your choice onto the battlefield under your control and the rest into their owners' graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BONEYARD_PARLEY, "Boneyard Parley", "{5}{B}{B}").spell(
        vec![
            TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Creature))
                .up_to(Amount::Fixed(5)),
        ],
        Effect::seq(vec![
            Effect::exile(Objects::EachTarget).named("exiled"),
            Effect::ChosenBy {
                chooser: PlayerRef::EachOpponent,
                effect: Box::new(Effect::separate_piles(
                    CardSource::Those(Objects::named("exiled")),
                    PlayerRef::Controller,
                    CardDestination::Battlefield,
                    CardDestination::Graveyard,
                )),
            },
        ]),
    )
}
