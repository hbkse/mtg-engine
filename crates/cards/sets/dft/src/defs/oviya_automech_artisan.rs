use crate::helpers::*;
use crate::ids::OVIYA_AUTOMECH_ARTISAN;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Artifact;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Oviya, Automech Artisan: Each creature that's attacking one of your opponents has trample.
// {G}, {T}: You may put a creature or Vehicle card from your hand onto the battlefield. If you put an artifact onto the battlefield this way, put two +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OVIYA_AUTOMECH_ARTISAN,
        "Oviya, Automech Artisan",
        "{3}{G}",
        &["Human", "Artificer"],
        1,
        2,
    )
    .legendary()
    .with_ability(Ability::grant(
        ObjectFilter::creature().attacking_player(ControllerFilter::Opponent),
        Keyword::Trample,
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{G}")), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: creature_or_vehicle_card(FilterZone::Hand),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("taken"),
                        filter: ObjectFilter::permanent().with_type(Artifact),
                    },
                    plus_one(Objects::named("taken"), 2),
                ),
            ]),
        )
        .with_text("{G}, {T}: You may put a creature or Vehicle card from your hand onto the battlefield. If you put an artifact onto the battlefield this way, put two +1/+1 counters on it."),
    )
}
