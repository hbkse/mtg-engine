use crate::helpers::*;
use crate::ids::BLESSED_REINCARNATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Blessed Reincarnation: Exile target creature an opponent controls. That player reveals cards from the top of their library until a creature card is revealed. The player puts that card onto the battlefield, then shuffles the rest into their library.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLESSED_REINCARNATION, "Blessed Reincarnation", "{3}{U}")
        .with_keywords(&[Keyword::Rebound])
        .spell(
            vec![TargetSpec::object(opponents_creature())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::RevealUntil {
                    player: PlayerRef::ControllerOfTarget(0),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::ShuffleLibrary,
                    count: None,
                    choose: None,
                },
            ]),
        )
}
