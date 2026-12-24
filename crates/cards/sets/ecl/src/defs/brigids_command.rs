use crate::helpers::*;
use crate::ids::BRIGIDS_COMMAND;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Brigid's Command: Choose two —
// • Create a token that's a copy of target Kithkin you control.
// • Target player creates a 1/1 green and white Kithkin creature token.
// • Target creature you control gets +3/+3 until end of turn.
// • Target creature you control fights target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BRIGIDS_COMMAND, "Brigid's Command", "{1}{G}{W}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Kithkin"])
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().you_control().subtype("Kithkin"),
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
                    Effect::CreateTokens {
                        player: PlayerRef::Target(0),
                        token: Box::new(token("ecl", token_ids::KITHKIN)),
                        count: Amount::Fixed(1),
                        tapped: false,
                        counters: vec![],
                        attached_to: None,
                    },
                ),
                (
                    vec![TargetSpec::object(creatures_you_control())],
                    Effect::pump(0, 3, 3),
                ),
                (
                    vec![
                        TargetSpec::object(creatures_you_control()),
                        TargetSpec::object(opponents_creature()),
                    ],
                    Effect::Fight {
                        a: Objects::Target(0),
                        b: Objects::Target(1),
                    },
                ),
            ],
        )
}
