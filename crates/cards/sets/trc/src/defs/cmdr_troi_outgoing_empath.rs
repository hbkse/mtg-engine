use crate::ids::CMDR_TROI_OUTGOING_EMPATH;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Cmdr. Troi, Outgoing Empath: Vigilance
// {T}: Target opponent whose turn it is may cast a spell from their hand without paying its mana cost. If they do, you copy that spell. You may choose new targets for the copy. If they don't, you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CMDR_TROI_OUTGOING_EMPATH,
        "Cmdr. Troi, Outgoing Empath",
        "{2}{U}{R}",
        &["Betazoid", "Human", "Advisor"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::with_filter(TargetFilter::PlayerWhere {
                who: ControllerFilter::Opponent,
                condition: Box::new(Condition::SamePlayer(
                    PlayerRef::ThatPlayer,
                    PlayerRef::ActivePlayer,
                )),
                only_as_chosen: false,
            })],
            Effect::seq(vec![
                // Rule 608.2g: cast while this resolves; 305.9: a land can't be,
                // but a land card's Adventure can (716.3).
                Effect::may_cast(
                    Objects::Matching(
                        ObjectFilter::card_in_hand()
                            .controlled_by_target(0)
                            .any_of(vec![
                                ObjectFilter::card_in_hand().not_type(CardType::Land),
                                ObjectFilter::card_in_hand().with_adventure(),
                            ]),
                    ),
                    true,
                )
                .cast_by(PlayerRef::Target(0))
                .named("cast"),
                Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: Amount::named("cast"),
                        n: 1,
                    },
                    // Rules 707.10, 707.10c.
                    Effect::copy_spells(Objects::CastThisWay),
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("{T}: Target opponent whose turn it is may cast a spell from their hand without paying its mana cost. If they do, you copy that spell. You may choose new targets for the copy. If they don't, you draw a card."),
    )
}
