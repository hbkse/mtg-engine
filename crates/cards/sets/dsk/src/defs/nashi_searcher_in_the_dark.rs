use crate::helpers::*;
use crate::ids::NASHI_SEARCHER_IN_THE_DARK;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Nashi, Searcher in the Dark: Menace
// Whenever Nashi deals combat damage to a player, you mill that many cards. You may put any number of legendary and/or enchantment cards from among them into your hand. If you put no cards into your hand this way, put a +1/+1 counter on Nashi.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(
        NASHI_SEARCHER_IN_THE_DARK,
        "Nashi, Searcher in the Dark",
        "{U}{B}",
        &["Rat", "Ninja", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::EventAmount,
                }.named("milled"),
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    // Rule 701.17c: wherever they went.
                    filter: any()
                        .among(Objects::named("milled"))
                        .any_of(vec![
                            any().supertype(Supertype::Legendary),
                            any().with_type(CardType::Enchantment),
                        ]),
                    count: Amount::Fixed(i32::MAX),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }.named("chosen"),
                Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: count(any().among(Objects::named("chosen"))),
                        n: 1,
                    },
                    Effect::ReturnToHand(Objects::named("chosen")),
                    plus_one(Objects::This, 1),
                ),
            ]),
        )
        .with_text("Whenever Nashi deals combat damage to a player, you mill that many cards. You may put any number of legendary and/or enchantment cards from among them into your hand. If you put no cards into your hand this way, put a +1/+1 counter on Nashi."),
    )
}
