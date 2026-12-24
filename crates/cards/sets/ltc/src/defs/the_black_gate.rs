use crate::helpers::*;
use crate::ids::THE_BLACK_GATE;
use mtg_engine_core::ability::{Ability, Cost, EnterChoiceKind, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// The Black Gate: As The Black Gate enters, you may pay 3 life. If you don't, it enters tapped.
// {T}: Add {B}.
// {1}{B}, {T}: Choose a player with the most life or tied for most life. Target creature can't be blocked by creatures that player controls this turn.
pub fn card() -> CardDefinition {
    // "Has the most life or is tied for it": no player has more life.
    let most_life = |of: PlayerRef| Condition::AmountAtLeast {
        amount: Amount::Minus(
            Box::new(Amount::LifeOf(of)),
            Box::new(Amount::GreatestForPlayers {
                players: PlayerRef::EachPlayer,
                amount: Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
            }),
        ),
        n: 0,
    };
    // Rule 611.2c: whatever creatures that player controls as blockers are
    // declared.
    let unblockable_by = |who: ControllerFilter| {
        Effect::restrict(
            Objects::Target(0),
            Restriction::CantBeBlockedBy(ObjectFilter::creature().controlled_by(who)),
        )
    };
    CardDefinition::land(THE_BLACK_GATE, "The Black Gate")
        .legendary()
        .with_subtypes(&["Gate"])
        .with_ability(Ability::as_enters_choose(
            EnterChoiceKind::PayLifeOrEnterTapped(3),
        ))
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}"), Cost::Tap],
                vec![TargetSpec::creature()],
                // Rule 608.2d: with both players tied, which one is your
                // choice; otherwise there's only one to choose.
                Effect::if_else(
                    most_life(PlayerRef::Controller),
                    Effect::if_else(
                        most_life(PlayerRef::EachOpponent),
                        Effect::ChoiceOf(vec![
                            unblockable_by(ControllerFilter::Opponent),
                            unblockable_by(ControllerFilter::You),
                        ]),
                        unblockable_by(ControllerFilter::You),
                    ),
                    unblockable_by(ControllerFilter::Opponent),
                ),
            )
            .with_text("{1}{B}, {T}: Choose a player with the most life or tied for most life. Target creature can't be blocked by creatures that player controls this turn."),
        )
}
