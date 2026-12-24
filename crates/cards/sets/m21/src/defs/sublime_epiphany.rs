use crate::helpers::*;
use crate::ids::SUBLIME_EPIPHANY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Sublime Epiphany: Choose one or more —
// • Counter target spell.
// • Counter target activated or triggered ability.
// • Return target nonland permanent to its owner's hand.
// • Create a token that's a copy of target creature you control.
// • Target player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUBLIME_EPIPHANY, "Sublime Epiphany", "{4}{U}{U}")
        .modal_choose(
            5,
            false,
            vec![
                (vec![TargetSpec::spell()], Effect::counter(0)),
                (vec![TargetSpec::stack_ability()], Effect::counter(0)),
                (
                    vec![TargetSpec::object(nonland_permanent())],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::creature().you_control()],
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        tapped: false,
                        of: Objects::Target(0),
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: Default::default(),
                    },
                ),
                (
                    vec![TargetSpec::player()],
                    Effect::DrawCards {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(1),
                    },
                ),
            ],
        )
        .choosing_at_least(1)
}
