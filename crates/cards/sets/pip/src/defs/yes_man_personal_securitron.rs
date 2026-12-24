use crate::helpers::ice_age;
use crate::helpers::*;
use crate::ids::YES_MAN_PERSONAL_SECURITRON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Yes Man, Personal Securitron: {T}: Target opponent gains control of Yes Man. When they do, you draw two cards and put a quest counter on Yes Man. Activate only during your turn.
// Wild Card — When Yes Man leaves the battlefield, its owner creates a tapped 1/1 white Soldier creature token for each quest counter on it.
pub fn card() -> CardDefinition {
    let quest = || named("quest");
    let give = || Effect::GainControl {
        what: Objects::This,
        player: PlayerRef::Target(0),
        until_end_of_turn: false,
    };
    let theirs = || Condition::Matches {
        what: Objects::This,
        filter: ObjectFilter::attached_self().controlled_by_target(0),
    };
    CardDefinition::creature(YES_MAN_PERSONAL_SECURITRON, "Yes Man, Personal Securitron", "{2}{W}", &["Robot"], 2, 2)
        .also_type(CardType::Artifact)
        .legendary()
        .with_ability(ice_age::only_if(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::opponent()],
                // Rule 603.12: "when they do" only if they gained control of it:
                // it's still on the battlefield, and wasn't theirs already.
                Effect::if_else(
                    theirs(),
                    give(),
                    Effect::seq(vec![
                        give(),
                        Effect::when(
                            theirs(),
                            Effect::ReflexiveTrigger {
                                targets: vec![],
                                effect: Box::new(Effect::seq(vec![
                                    Effect::draw(2),
                                    put_counters(Objects::This, quest(), 1),
                                ])),
                            },
                        ),
                    ]),
                ),
            )
            .with_text("{T}: Target opponent gains control of Yes Man. When they do, you draw two cards and put a quest counter on Yes Man. Activate only during your turn."),
            Condition::YourTurn,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::CreateTokens {
                    player: PlayerRef::OwnerOfThis,
                    token: Box::new(token("pip", token_ids::SOLDIER_1_1_WHITE)),
                    // As it last existed (603.10a).
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(quest()),
                    },
                    tapped: true,
                    counters: vec![],
                    attached_to: None,
                },
            )
            .with_text("Wild Card — When Yes Man leaves the battlefield, its owner creates a tapped 1/1 white Soldier creature token for each quest counter on it."),
        )
}
