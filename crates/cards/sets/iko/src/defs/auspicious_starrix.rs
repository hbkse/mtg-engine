use crate::helpers::*;
use crate::ids::AUSPICIOUS_STARRIX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Auspicious Starrix: Mutate {5}{G} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Whenever this creature mutates, exile cards from the top of your library until you exile X permanent cards, where X is the number of times this creature has mutated. Put those permanent cards onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AUSPICIOUS_STARRIX,
        "Auspicious Starrix",
        "{4}{G}",
        &["Elk", "Beast"],
        6,
        6,
    )
    .mutate("{5}{G}")
    .with_ability(
        Ability::triggered(
            Trigger::this_mutates(),
            vec![],
            Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Controller,
                    until: ExileUntil::MatchingCount {
                        filter: permanent_card(FilterZone::Exile),
                        count: Amount::times_this_mutated(),
                    },
                    with_source: false,
                }
                .named("exiled"),
                Effect::put_onto_battlefield(Objects::Matching(
                    permanent_card(FilterZone::Exile).among(Objects::named("exiled")),
                )),
            ]),
        )
        .with_text("Whenever this creature mutates, exile cards from the top of your library until you exile X permanent cards, where X is the number of times this creature has mutated. Put those permanent cards onto the battlefield."),
    )
}
