use crate::helpers::*;
use crate::ids::ADRESTIA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Adrestia: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
// Whenever Adrestia attacks, if an Assassin crewed it this turn, draw a card. Adrestia becomes an Assassin in addition to its other types until end of turn.
// Crew 1
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ADRESTIA, "Adrestia", "{3}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 3)
        .with_keywords(&[Keyword::Islandwalk])
        .with_ability(
            // Each creature is judged as it was when it was tapped to crew.
            Ability::triggered_if(
                Trigger::this_attacks(),
                Condition::crewed_this_turn_by(ObjectFilter::permanent().subtype("Assassin")),
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::Continuous {
                        what: Objects::This,
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_subtypes: vec!["Assassin".into()],
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                ]),
            )
            .with_text("Whenever Adrestia attacks, if an Assassin crewed it this turn, draw a card. Adrestia becomes an Assassin in addition to its other types until end of turn."),
        )
        .with_ability(Ability::crew(1))
}
