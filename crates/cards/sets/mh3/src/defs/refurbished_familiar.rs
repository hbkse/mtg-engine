use crate::helpers::*;
use crate::ids::REFURBISHED_FAMILIAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Refurbished Familiar: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// Flying
// When this creature enters, each opponent discards a card. For each opponent who can't, you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(REFURBISHED_FAMILIAR, "Refurbished Familiar", "{3}{B}", &["Zombie", "Rat"], 2, 1)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Affinity(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
        ))
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: count(
                            ObjectFilter::card_in_hand().owned_by(ControllerFilter::ThatPlayer),
                        ),
                        n: 1,
                    },
                    discard_for(1, PlayerRef::ThatPlayer),
                    Effect::draw(1),
                )),
            })
            .with_text("When this creature enters, each opponent discards a card. For each opponent who can't, you draw a card."),
        )
}
