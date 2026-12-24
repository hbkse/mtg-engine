use crate::helpers::*;
use crate::ids::SHAUN_REBECCA_AGENTS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Shaun & Rebecca, Agents: Vigilance
// When Shaun & Rebecca enters, search your graveyard, hand, and library for a card named The Animus and put it onto the battlefield, then shuffle.
// {T}: Add {C}. When you do, mill two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHAUN_REBECCA_AGENTS, "Shaun & Rebecca, Agents", "{1}{G}{W}{U}", &["Human", "Assassin", "Scientist"], 4, 4)
        .legendary()
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::when_enters(Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Several(vec![
                    CardSource::GraveyardOf(PlayerRef::Controller),
                    CardSource::HandOf(PlayerRef::Controller),
                    CardSource::LibraryOf(PlayerRef::Controller),
                ]),
                filter: ObjectFilter::in_zone(FilterZone::Any).named("The Animus"),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            })
            .with_text("When Shaun & Rebecca enters, search your graveyard, hand, and library for a card named The Animus and put it onto the battlefield, then shuffle."),
        )
        // Rule 605.1a: a mana ability; its reflexive trigger (603.12)
        // isn't, and uses the stack.
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::seq(vec![
                Effect::add_mana(ManaType::Colorless),
                Effect::ReflexiveTrigger {
                    targets: vec![],
                    effect: Box::new(Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(2),
                    }),
                },
            ]),
        ))
}
