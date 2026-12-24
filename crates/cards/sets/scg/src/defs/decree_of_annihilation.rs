use crate::ids::DECREE_OF_ANNIHILATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Decree of Annihilation: Exile all artifacts, creatures, and lands from the battlefield, all cards from all graveyards, and all cards from all hands.
// Cycling {5}{R}{R} ({5}{R}{R}, Discard this card: Draw a card.)
// When you cycle this card, destroy all lands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        DECREE_OF_ANNIHILATION,
        "Decree of Annihilation",
        "{8}{R}{R}",
    )
    .spell(
        vec![],
        Effect::exile(Objects::Matching(
            ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                ObjectFilter::permanent().any_type(&[
                    CardType::Artifact,
                    CardType::Creature,
                    CardType::Land,
                ]),
                ObjectFilter::card_in_graveyard(),
                ObjectFilter::card_in_hand(),
            ]),
        )),
    )
    .with_ability(Ability::cycling("{5}{R}{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::CycleThis,
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent().with_type(CardType::Land),
            )),
        )
        .with_text("When you cycle this card, destroy all lands."),
    )
}
