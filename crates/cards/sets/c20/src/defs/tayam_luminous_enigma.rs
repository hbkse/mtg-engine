use crate::helpers::*;
use crate::ids::TAYAM_LUMINOUS_ENIGMA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Tayam, Luminous Enigma: Each other creature you control enters with an additional vigilance counter on it.
// {3}, Remove three counters from among creatures you control: Mill three cards, then return a permanent card with mana value 3 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAYAM_LUMINOUS_ENIGMA,
        "Tayam, Luminous Enigma",
        "{1}{W}{B}{G}",
        &["Nightmare", "Beast"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: creatures_you_control().other(),
        counter: named("vigilance"),
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{3}"),
                // Any three counters, of any kinds (ruling).
                Cost::RemoveCountersFrom {
                    one_object: false,
                    from: creatures_you_control(),
                    counter: None,
                    count: Amount::Fixed(3),
                },
            ],
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: permanent_card(FilterZone::Graveyard).max_mana_value(3),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("{3}, Remove three counters from among creatures you control: Mill three cards, then return a permanent card with mana value 3 or less from your graveyard to the battlefield."),
    )
}
