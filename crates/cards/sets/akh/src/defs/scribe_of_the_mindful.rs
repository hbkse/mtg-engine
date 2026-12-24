use crate::helpers::*;
use crate::ids::SCRIBE_OF_THE_MINDFUL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Scribe of the Mindful: {1}, {T}, Sacrifice this creature: Return target instant or sorcery card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCRIBE_OF_THE_MINDFUL, "Scribe of the Mindful", "{2}{U}", &["Human", "Cleric"], 2, 2)
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .any_type(&[CardType::Instant, CardType::Sorcery]),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{1}, {T}, Sacrifice this creature: Return target instant or sorcery card from your graveyard to your hand."),
    )
}
