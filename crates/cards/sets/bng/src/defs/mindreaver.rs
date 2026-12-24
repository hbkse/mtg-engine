use crate::helpers::*;
use crate::ids::MINDREAVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mindreaver: Heroic — Whenever you cast a spell that targets this creature, exile the top three cards of target player's library.
// {U}{U}, Sacrifice this creature: Counter target spell with the same name as a card exiled with this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MINDREAVER, "Mindreaver", "{U}{U}", &["Human", "Wizard"], 2, 1)
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
                vec![TargetSpec::player()],
                Effect::ExileWithSource(Objects::TopOfLibrary {
                    of: PlayerRef::Target(0),
                    count: Box::new(Amount::Fixed(3)),
                }),
            )
            .with_text("Heroic — Whenever you cast a spell that targets this creature, exile the top three cards of target player's library."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{U}{U}"), Cost::SacrificeThis],
                vec![TargetSpec::object(ObjectFilter::spell().shares(
                    SharedQuality::Name,
                    ObjectFilter::card_in_exile().exiled_with_source(),
                ))],
                Effect::counter(0),
            )
            .with_text("{U}{U}, Sacrifice this creature: Counter target spell with the same name as a card exiled with this creature."),
        )
}
