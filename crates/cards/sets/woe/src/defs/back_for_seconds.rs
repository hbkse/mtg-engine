use crate::helpers::*;
use crate::ids::BACK_FOR_SECONDS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Back for Seconds: Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
// Return up to two target creature cards from your graveyard to your hand. If this spell was bargained, you may put one of those cards with mana value 4 or less onto the battlefield instead of putting it into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BACK_FOR_SECONDS, "Back for Seconds", "{2}{B}")
        .with_ability(Ability::bargain())
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard()).up_to(Amount::Fixed(2))],
            Effect::if_else(
                Condition::bargained(),
                Effect::seq(vec![
                    // Rule 608.2d: "you may": up to one of the targets with
                    // mana value 4 or less.
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_graveyard()
                            .among_targets()
                            .max_mana_value(4),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("chosen"),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                    // The one moved is a new object: the other target (still
                    // in the graveyard) goes to the hand.
                    Effect::ReturnToHand(Objects::EachTarget),
                ]),
                Effect::ReturnToHand(Objects::EachTarget),
            ),
        )
}
