use crate::helpers::*;
use crate::ids::BOSEIJU_WHO_ENDURES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Boseiju, Who Endures: {T}: Add {G}.
// Channel — {1}{G}, Discard this card: Destroy target artifact, enchantment, or nonbasic land an opponent controls. That player may search their library for a land card with a basic land type, put it onto the battlefield, then shuffle. This ability costs {1} less to activate for each legendary creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::land(BOSEIJU_WHO_ENDURES, "Boseiju, Who Endures")
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::Green))
        .with_ability(legendary_channel(
            "{1}{G}",
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .opponent_controls()
                    .any_of(vec![
                        ObjectFilter::permanent().with_type(CardType::Artifact),
                        ObjectFilter::permanent().with_type(CardType::Enchantment),
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .not_supertype(Supertype::Basic),
                    ]),
            )],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::ForEachPlayer {
                    players: PlayerRef::ControllerOfTarget(0),
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::Search {
                            shuffle: true,
                            filter: ObjectFilter::card_in_library()
                                .with_type(CardType::Land)
                                .subtype("Plains")
                                .subtype("Island")
                                .subtype("Swamp")
                                .subtype("Mountain")
                                .subtype("Forest"),
                            max: Amount::Fixed(1),
                            together: vec![],
                            destination: CardDestination::Battlefield,
                        }),
                    }),
                },
            ]),
            "Channel — {1}{G}, Discard this card: Destroy target artifact, enchantment, or nonbasic land an opponent controls. That player may search their library for a land card with a basic land type, put it onto the battlefield, then shuffle. This ability costs {1} less to activate for each legendary creature you control.",
        ))
}
