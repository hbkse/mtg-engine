use crate::ids::GUILD_FEUD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Guild Feud: At the beginning of your upkeep, target opponent reveals the top three cards of their library, may put a creature card from among them onto the battlefield, then puts the rest into their graveyard. You do the same with the top three cards of your library. If two creatures are put onto the battlefield this way, those creatures fight each other.
pub fn card() -> CardDefinition {
    let reveal_and_put = |who: PlayerRef, name: &'static str| {
        Effect::seq(vec![
            Effect::Reveal(Objects::TopOfLibrary {
                of: who,
                count: Box::new(Amount::Fixed(3)),
            }),
            Effect::ChooseCards {
                chooser: who,
                from: CardSource::TopOfLibraryOf { of: who, count: 3 },
                filter: ObjectFilter::in_zone(FilterZone::Library).with_type(CardType::Creature),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Graveyard,
                together: vec![],
            }
            .named(name),
        ])
    };
    CardDefinition::enchantment(GUILD_FEUD, "Guild Feud", "{5}{R}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                reveal_and_put(PlayerRef::Target(0), "theirs"),
                reveal_and_put(PlayerRef::Controller, "yours"),
                // Rule 701.14a: each creature put onto the battlefield this
                // way is under its owner's control, so it's one of each side.
                Effect::Fight {
                    a: Objects::named("theirs"),
                    b: Objects::named("yours"),
                },
            ]),
        )
        .with_text("At the beginning of your upkeep, target opponent reveals the top three cards of their library, may put a creature card from among them onto the battlefield, then puts the rest into their graveyard. You do the same with the top three cards of your library. If two creatures are put onto the battlefield this way, those creatures fight each other."),
    )
}
