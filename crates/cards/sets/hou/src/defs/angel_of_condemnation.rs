use crate::helpers::*;
use crate::ids::ANGEL_OF_CONDEMNATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Angel of Condemnation: Flying, vigilance
// {2}{W}, {T}: Exile another target creature. Return that card to the battlefield under its owner's control at the beginning of the next end step.
// {2}{W}, {T}, Exert this creature: Exile another target creature until this creature leaves the battlefield. (An exerted creature won't untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANGEL_OF_CONDEMNATION, "Angel of Condemnation", "{2}{W}{W}", &["Angel"], 3, 3).with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // Rule 603.7c: the exiled card, fixed now.
                at_next_end_step(Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }),
            ]),
        )
        .with_text("{2}{W}, {T}: Exile another target creature. Return that card to the battlefield under its owner's control at the beginning of the next end step."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}"), Cost::Tap, Cost::ExertThis],
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("{2}{W}, {T}, Exert this creature: Exile another target creature until this creature leaves the battlefield."),
    )
}
