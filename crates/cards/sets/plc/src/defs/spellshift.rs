use crate::ids::SPELLSHIFT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spellshift: Counter target instant or sorcery spell. Its controller reveals cards from the top of their library until they reveal an instant or sorcery card. That player may cast that card without paying its mana cost. Then the player shuffles.
pub fn card() -> CardDefinition {
    let its_controller = || PlayerRef::ControllerOfTarget(0);
    CardDefinition::instant(SPELLSHIFT, "Spellshift", "{3}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
        )],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::RevealUntil {
                player: its_controller(),
                filter: ObjectFilter::card_in_library()
                    .any_type(&[CardType::Instant, CardType::Sorcery]),
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                count: None,
                choose: None,
            }
            .named("revealed"),
            Effect::CastIfAble {
                less: 0,
                what: Objects::named("revealed"),
                player: its_controller(),
                free: true,
                optional: true,
                exiled_instead_of_graveyard: false,
                cost: None,
                any_mana: false,
                transformed: false,
                face_down: false,
                spell_max_mana_value: None,
                spells: None,
            },
            Effect::Shuffle {
                player: its_controller(),
            },
        ]),
    )
}
