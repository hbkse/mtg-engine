use crate::helpers::*;
use crate::ids::COVETED_JEWEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Coveted Jewel: When this artifact enters, draw three cards.
// {T}: Add three mana of any one color.
// Whenever one or more creatures an opponent controls attack you and aren't blocked, that player draws three cards and gains control of this artifact. Untap it.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(COVETED_JEWEL, "Coveted Jewel", "{6}")
        .with_ability(Ability::triggered(Trigger::this_enters(), vec![], Effect::draw(3)).with_text("When this artifact enters, draw three cards."))
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 3,
            }),
        ))
        .with_ability(
            Ability::triggered(
                // Rules 509.1h, 603.2c: once, as blockers are declared, for all
                // of them.
                Trigger::OneOrMore(EventFilter::new(EventKind::Unblocked).object(
                    ObjectFilter::creature()
                        .opponent_controls()
                        .attacking_player(ControllerFilter::You),
                )),
                vec![],
                // "That player": with two players, the opponent.
                Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::EachOpponent,
                        count: Amount::Fixed(3),
                    },
                    Effect::GainControl {
                        what: Objects::This,
                        player: PlayerRef::EachOpponent,
                        until_end_of_turn: false,
                    },
                    Effect::Untap(Objects::This),
                ]),
            )
            .with_text("Whenever one or more creatures an opponent controls attack you and aren't blocked, that player draws three cards and gains control of this artifact. Untap it."),
        )
}
