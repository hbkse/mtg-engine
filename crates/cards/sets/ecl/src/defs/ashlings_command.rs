use crate::helpers::*;
use crate::ids::ASHLINGS_COMMAND;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ashling's Command: Choose two —
// • Create a token that's a copy of target Elemental you control.
// • Target player draws two cards.
// • Ashling's Command deals 2 damage to each creature target player controls.
// • Target player creates two Treasure tokens.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ASHLINGS_COMMAND, "Ashling's Command", "{3}{U}{R}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Elemental"])
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().you_control().subtype("Elemental"),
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
                    Effect::DrawCards {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(2),
                    },
                ),
                (
                    vec![TargetSpec::player()],
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Each(ObjectFilter::creature().controlled_by_target(0)),
                        amount: Amount::Fixed(2),
                    },
                ),
                (
                    vec![TargetSpec::player()],
                    Effect::CreateTokens {
                        player: PlayerRef::Target(0),
                        token: Box::new(token("ecl", token_ids::TREASURE)),
                        count: Amount::Fixed(2),
                        tapped: false,
                        counters: vec![],
                        attached_to: None,
                    },
                ),
            ],
        )
}
