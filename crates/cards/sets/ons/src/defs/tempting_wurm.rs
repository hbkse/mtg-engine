use crate::ids::TEMPTING_WURM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tempting Wurm: When this creature enters, each opponent may put any number of artifact, creature, enchantment, and/or land cards from their hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TEMPTING_WURM, "Tempting Wurm", "{1}{G}", &["Wurm"], 5, 5)
        .with_ability(
            Ability::when_enters(Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::ChooseCards {
                    chooser: PlayerRef::ThatPlayer,
                    from: CardSource::HandOf(PlayerRef::ThatPlayer),
                    filter: ObjectFilter::card_in_hand().any_type(&[
                        CardType::Artifact,
                        CardType::Creature,
                        CardType::Enchantment,
                        CardType::Land,
                    ]),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                }),
            })
            .with_text("When this creature enters, each opponent may put any number of artifact, creature, enchantment, and/or land cards from their hand onto the battlefield."),
        )
}
