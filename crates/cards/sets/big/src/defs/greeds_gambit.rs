use crate::helpers::*;
use crate::ids::GREEDS_GAMBIT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Greed's Gambit: When this enchantment enters, you draw three cards, gain 6 life, and create three 2/1 black Bat creature tokens with flying.
// At the beginning of your end step, you discard a card, lose 2 life, and sacrifice a creature.
// When this enchantment leaves the battlefield, you discard three cards, lose 6 life, and sacrifice three creatures.
pub fn card() -> CardDefinition {
    let sacrifice = |n| Effect::PlayerSacrifices {
        player: PlayerRef::Controller,
        filter: ObjectFilter::creature(),
        count: Amount::Fixed(n),
    };
    CardDefinition::enchantment(GREEDS_GAMBIT, "Greed's Gambit", "{3}{B}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::draw(3),
                Effect::gain_life(6),
                Effect::create_tokens(token("big", token_ids::BAT_2_1_BLACK), 3),
            ]))
            .with_text("When this enchantment enters, you draw three cards, gain 6 life, and create three 2/1 black Bat creature tokens with flying."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::seq(vec![discard(1), lose(2, PlayerRef::Controller), sacrifice(1)]),
            )
            .with_text("At the beginning of your end step, you discard a card, lose 2 life, and sacrifice a creature."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::leaves_battlefield(ObjectFilter::attached_self()),
                vec![],
                Effect::seq(vec![discard(3), lose(6, PlayerRef::Controller), sacrifice(3)]),
            )
            .with_text("When this enchantment leaves the battlefield, you discard three cards, lose 6 life, and sacrifice three creatures."),
        )
}
