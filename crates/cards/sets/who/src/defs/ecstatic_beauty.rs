use crate::helpers::may_play_top;
use crate::ids::ECSTATIC_BEAUTY;
use mtg_engine_core::ability::KeywordAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Ecstatic Beauty: Exile the top three cards of your library. You may play those cards until end of turn. Put four time counters on each of those cards that has suspend.
// Suspend 4—{R}
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ECSTATIC_BEAUTY, "Ecstatic Beauty", "{2}{R}")
        .spell(
            vec![],
            Effect::seq(vec![
                may_play_top(3, None, PlayUntil::EndOfTurn),
                Effect::PutCounters {
                    on: Objects::Matching(
                        ObjectFilter::card_in_exile()
                            .with_keyword_ability(KeywordAbility::Suspend, true)
                            .among(Objects::named("exiled")),
                    ),
                    counter: CounterKind::time(),
                    count: Amount::Fixed(4),
                },
            ]),
        )
        .suspend(4, "{R}")
}
