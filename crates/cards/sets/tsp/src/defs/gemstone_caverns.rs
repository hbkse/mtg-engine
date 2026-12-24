use crate::helpers::*;
use crate::ids::GEMSTONE_CAVERNS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Gemstone Caverns: If this card is in your opening hand and you're not the starting player, you may begin the game with Gemstone Caverns on the battlefield with a luck counter on it. If you do, exile a card from your hand.
// {T}: Add {C}. If Gemstone Caverns has a luck counter on it, instead add one mana of any color.
pub fn card() -> CardDefinition {
    let luck = || CounterKind::Named("luck".to_string());
    CardDefinition::land(GEMSTONE_CAVERNS, "Gemstone Caverns")
        .legendary()
        .with_ability(Ability::Static(
            StaticAbility::may_begin_game_on_battlefield()
                .if_not_starting_player()
                .beginning_with_counters(luck(), 1)
                .then_exile_from_hand(1),
        ))
        .with_ability(tap_mana_ability(Effect::if_else(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().with_counter(luck()),
            },
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
            Effect::add_mana(ManaType::Colorless),
        )))
}
