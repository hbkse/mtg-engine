use crate::ids::RITE_OF_RENEWAL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Rite of Renewal: Return up to two target permanent cards from your graveyard to your hand. Target player shuffles up to four target cards from their graveyard into their library. Exile Rite of Renewal.
pub fn card() -> CardDefinition {
    let permanent_card = || {
        TargetSpec::object(ObjectFilter::card_in_graveyard().you_control().any_type(&[
            CardType::Artifact,
            CardType::Battle,
            CardType::Creature,
            CardType::Enchantment,
            CardType::Land,
            CardType::Planeswalker,
        ]))
        .optional()
    };
    let from_their_graveyard =
        || TargetSpec::object(ObjectFilter::card_in_graveyard().controlled_by_target(2)).optional();
    // The cards chosen for these targets, moved together by one instruction.
    let targets = |indices: &[usize]| {
        Objects::Matching(
            ObjectFilter::card_in_graveyard().any_of(
                indices
                    .iter()
                    .map(|i| ObjectFilter::card_in_graveyard().with(Predicate::IsTarget(*i)))
                    .collect(),
            ),
        )
    };
    CardDefinition::sorcery(RITE_OF_RENEWAL, "Rite of Renewal", "{3}{G}").spell(
        // Rules 601.2c / 115.3: "up to two target permanent cards" (targets
        // 0-1), "target player" (2) and "up to four target cards" (3-6) are
        // three instances of the word "target": each takes a card at most
        // once, and a card may be chosen for two of them.
        vec![
            permanent_card(),
            permanent_card(),
            TargetSpec::player().separate_word(),
            from_their_graveyard().separate_word(),
            from_their_graveyard(),
            from_their_graveyard(),
            from_their_graveyard(),
        ],
        Effect::seq(vec![
            Effect::ReturnToHand(targets(&[0, 1])),
            // Rules 701.24a / 701.24d: "shuffles ... into their library" is
            // one shuffle of the target player's library, even with no card.
            Effect::PutIntoLibrary {
                what: targets(&[3, 4, 5, 6]),
                position: LibraryPosition::Top,
            },
            Effect::Shuffle {
                player: PlayerRef::Target(2),
            },
            Effect::exile(Objects::This),
        ]),
    )
}
