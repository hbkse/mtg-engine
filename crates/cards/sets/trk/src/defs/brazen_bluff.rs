use crate::helpers::*;
use crate::ids::BRAZEN_BLUFF;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Brazen Bluff: Choose target noncreature spell an opponent controls. That player may exile it. If they don't, you may cast a noncreature spell from your hand without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BRAZEN_BLUFF, "Brazen Bluff", "{R}{R}").spell(
        vec![TargetSpec::object(noncreature_spell().opponent_controls())],
        Effect::seq(vec![
            // Rule 608.2d: the opponent decides whether to exile it.
            Effect::ChosenBy {
                chooser: PlayerRef::ControllerOfTarget(0),
                effect: Box::new(Effect::Optional {
                    effect: Box::new(Effect::exile(Objects::Target(0))),
                }),
            }
            .named("exiled"),
            Effect::when(
                Condition::AmountEquals {
                    amount: Amount::named("exiled"),
                    n: 0,
                },
                // Rules 601.2b-c / 716.3: "a noncreature spell" is the spell
                // as proposed (an Adventure, a modal double-faced card's
                // face), not the card.
                // Rule 608.2g: "you may cast a ... spell": up to one.
                Effect::cast_any_number(
                    Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                    true,
                )
                .cast_up_to(1)
                .casting_spells(noncreature_spell()),
            ),
        ]),
    )
}
