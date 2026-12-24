use crate::ids::KANG_PRIME;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ExileUntil, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Kang Prime: Flying
// Whenever Kang Prime enters or attacks, exile cards from the top of your library until you exile a nonland card. Put two time counters on that card. If it doesn't have suspend, it gains suspend. (At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. If it's a creature, it has haste.)
pub fn card() -> CardDefinition {
    let nonland = || ObjectFilter::card_in_exile().not_type(CardType::Land);
    // "That card": the nonland card that ended it.
    let that_card = || Objects::Matching(nonland().among(Objects::named("exiled")));
    CardDefinition::creature(
        KANG_PRIME,
        "Kang Prime",
        "{3}{U}{B}",
        &["Human", "Villain"],
        3,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Controller,
                    until: ExileUntil::Matching(nonland()),
                    with_source: false,
                }
                .named("exiled"),
                Effect::PutCounters {
                    on: that_card(),
                    counter: CounterKind::time(),
                    count: Amount::Fixed(2),
                },
                Effect::gain_suspend(that_card()),
            ]),
        )
        .with_text("Whenever Kang Prime enters or attacks, exile cards from the top of your library until you exile a nonland card. Put two time counters on that card. If it doesn't have suspend, it gains suspend."),
    )
}
