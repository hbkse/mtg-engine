use crate::helpers::*;
use crate::ids::TIBALT_THE_FIEND_BLOODED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tibalt, the Fiend-Blooded: +1: Draw a card, then discard a card at random.
// −4: Tibalt deals damage equal to the number of cards in target player's hand to that player.
// −6: Gain control of all creatures until end of turn. Untap them. They gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(TIBALT_THE_FIEND_BLOODED, "Tibalt, the Fiend-Blooded", "{R}{R}", "Tibalt", 2)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::DiscardAtRandom {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(1),
                    },
                ]),
            )
            .with_text("+1: Draw a card, then discard a card at random."),
        )
        .with_ability(
            Ability::loyalty(
                -4,
                vec![TargetSpec::player()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: count(ObjectFilter::card_in_hand().controlled_by_target(0)),
                },
            )
            .with_text("−4: Tibalt deals damage equal to the number of cards in target player's hand to that player."),
        )
        .with_ability(
            Ability::loyalty(
                -6,
                vec![],
                Effect::seq(vec![
                    Effect::GainControl {
                        what: Objects::Matching(ObjectFilter::creature()),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    },
                    Effect::Untap(Objects::Matching(ObjectFilter::creature())),
                    Effect::gain_keyword(Objects::Matching(ObjectFilter::creature()), Keyword::Haste),
                ]),
            )
            .with_text("−6: Gain control of all creatures until end of turn. Untap them. They gain haste until end of turn."),
        )
}
