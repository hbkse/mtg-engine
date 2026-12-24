use crate::helpers::*;
use crate::ids::ZETHI_ARCANE_BLADEMASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Zethi, Arcane Blademaster: Multikicker {W/U}
// When Zethi, Arcane Blademaster enters, exile up to X target instant cards from your graveyard, where X is the number of times Zethi was kicked. Put a kick counter on each of them.
// Whenever Zethi attacks, copy each exiled card you own with a kick counter on it. You may cast the copies.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZETHI_ARCANE_BLADEMASTER, "Zethi, Arcane Blademaster", "{1}{W}{U}", &["Human", "Soldier"], 3, 3)
        .legendary()
        .with_ability(Ability::multikicker("{W/U}"))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Instant),
                )
                .up_to(times_kicked())],
                Effect::seq(vec![
                    Effect::exile(Objects::EachTarget).named("exiled"),
                    put_counters(Objects::named("exiled"), named("kick"), 1),
                ]),
            )
            .with_text("When Zethi, Arcane Blademaster enters, exile up to X target instant cards from your graveyard, where X is the number of times Zethi was kicked. Put a kick counter on each of them."),
        )
        // Rule 707.12: the copies are cast as this resolves, paying their
        // costs.
        .with_ability(
            Ability::when_attacks(Effect::cast_copies_paying(Objects::Matching(
                ObjectFilter::card_in_exile()
                    .you_own()
                    .with_counter(named("kick")),
            )))
            .with_text("Whenever Zethi attacks, copy each exiled card you own with a kick counter on it. You may cast the copies."),
        )
}
