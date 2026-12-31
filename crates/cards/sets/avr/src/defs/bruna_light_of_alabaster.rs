use crate::ids::BRUNA_LIGHT_OF_ALABASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bruna, Light of Alabaster: Flying, vigilance
// Whenever Bruna attacks or blocks, you may attach to it any number of Auras on the battlefield and you may put onto the battlefield attached to it any number of Aura cards that could enchant it from your graveyard and/or hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRUNA_LIGHT_OF_ALABASTER,
        "Bruna, Light of Alabaster",
        "{3}{W}{W}{U}",
        &["Angel"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::attacks(ObjectFilter::attached_self()),
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![],
            Effect::seq(vec![
                // Rule 701.3b: an Aura that can't enchant Bruna stays put.
                Effect::choose_any_number(
                    PlayerRef::Controller,
                    ObjectFilter::permanent().subtype("Aura"),
                ).named("chosen"),
                Effect::Attach {
                    what: Objects::named("chosen"),
                    to: Objects::This,
                },
                // Rule 303.4f: an Aura that can't legally enchant it stays where it is.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandAndGraveyard,
                    filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Aura"),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("taken"),
                    owner_controls: true,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: Some(Objects::This),
                },
            ]),
        )
        .with_text("Whenever Bruna attacks or blocks, you may attach to it any number of Auras on the battlefield and you may put onto the battlefield attached to it any number of Aura cards that could enchant it from your graveyard and/or hand."),
    )
}
