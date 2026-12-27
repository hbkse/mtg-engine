use crate::ids::BLACK_WIDOW_SUPER_SPY;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ExileUntil, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Black Widow, Super Spy: Menace
// Whenever Black Widow deals combat damage to a player, that player exiles cards from the top of their library until they exile a nonland card. You may put a +1/+1 counter on Black Widow. If you don't, you may cast the exiled nonland card until end of turn and mana of any type can be spent to cast that spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLACK_WIDOW_SUPER_SPY,
        "Black Widow, Super Spy",
        "{1}{B}",
        &["Human", "Spy", "Hero"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                // Rule 701.13a: exiled one at a time until a nonland card.
                Effect::ExileFromTopUntil { with_source: false,
                    player: PlayerRef::Triggering,
                    until: ExileUntil::Matching(ObjectFilter::card_in_exile().not_type(CardType::Land)),
                }.named("exiled"),
                Effect::ChoiceOf(vec![
                    Effect::plus_one_counters_on_self(1).worded("Put a +1/+1 counter on Black Widow"),
                    Effect::MayPlay {
                        what: Objects::Matching(
                            ObjectFilter::card_in_exile()
                                .among(Objects::named("exiled"))
                                .not_type(CardType::Land),
                        ),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: true,
                        terms: PlayTerms {
                            any_mana: true,
                            ..Default::default()
                        },
                    }.worded("You may cast the exiled nonland card until end of turn"),
                ]),
            ]),
        )
        .with_text("Whenever Black Widow deals combat damage to a player, that player exiles cards from the top of their library until they exile a nonland card. You may put a +1/+1 counter on Black Widow. If you don't, you may cast the exiled nonland card until end of turn and mana of any type can be spent to cast that spell."),
    )
}
