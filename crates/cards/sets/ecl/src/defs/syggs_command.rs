use crate::helpers::*;
use crate::ids::SYGGS_COMMAND;
use mtg_engine_core::ability::Keyword::Lifelink;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sygg's Command: Choose two —
// • Create a token that's a copy of target Merfolk you control.
// • Creatures target player controls gain lifelink until end of turn.
// • Target player draws a card.
// • Tap target creature. Put a stun counter on it.
pub fn card() -> CardDefinition {
    // Rule 308.1: a Kindred sorcery with a creature type (308.2).
    CardDefinition::sorcery(SYGGS_COMMAND, "Sygg's Command", "{1}{W}{U}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Merfolk"])
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().you_control().subtype("Merfolk"),
                    )],
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        of: Objects::Target(0),
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: Default::default(),
                        tapped: false,
                    },
                ),
                (
                    vec![TargetSpec::player()],
                    Effect::gain_keyword(
                        Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
                        Lifelink,
                    ),
                ),
                (
                    vec![TargetSpec::player()],
                    Effect::DrawCards {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(1),
                    },
                ),
                (
                    vec![TargetSpec::creature()],
                    tap_and_stun(Objects::Target(0)),
                ),
            ],
        )
}
