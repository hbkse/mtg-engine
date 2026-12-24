use crate::helpers::*;
use crate::ids::EXPLORATORY_MISSION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Condition, Effect, ExileUntil, Objects, PlayTerms, PlayUntil, PlayerRef, Quantity,
};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Exploratory Mission: Landfall — Whenever a land you control enters, put a quest counter on this enchantment. Then exile cards from the top of your library until you exile a nonland card. You may play that card this turn. If this enchantment has five or more quest counters on it, add {R}{R}.
pub fn card() -> CardDefinition {
    let nonland_in_exile = || ObjectFilter::card_in_exile().not_type(CardType::Land);
    CardDefinition::enchantment(EXPLORATORY_MISSION, "Exploratory Mission", "{2}{R}{R}")
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                Effect::seq(vec![
                    put_counters(Objects::This, named("quest"), 1),
                    Effect::ExileFromTopUntil {
                        player: PlayerRef::Controller,
                        until: ExileUntil::Matching(nonland_in_exile()),
                        with_source: false,
                    }.named("exiled"),
                    Effect::MayPlay {
                        what: Objects::Matching(nonland_in_exile().among(Objects::named("exiled"))),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms::default(),
                    },
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Counters(named("quest")),
                            },
                            n: 5,
                        },
                        Effect::seq(vec![
                            Effect::add_mana(ManaType::Red),
                            Effect::add_mana(ManaType::Red),
                        ]),
                    ),
                ]),
            )
            .with_text("Landfall — Whenever a land you control enters, put a quest counter on this enchantment. Then exile cards from the top of your library until you exile a nonland card. You may play that card this turn. If this enchantment has five or more quest counters on it, add {R}{R}."),
        )
}
