use crate::ids::CHAMPION_OF_RHONAS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// You may exert this creature as it attacks. When you do, you may put a creature card from your hand onto the battlefield. (An exerted creature won't untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAMPION_OF_RHONAS,
        "Champion of Rhonas",
        "{3}{G}",
        &["Jackal", "Warrior"],
        3,
        3,
    )
    .with_ability(Ability::exert_as_it_attacks())
    // Rules 701.43d / 607.2h: the linked "when you do".
    .with_ability(
        Ability::triggered(
            Trigger::exerted_as_it_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    add_to_chosen: false,
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_hand()
                        .you_own()
                        .with_type(CardType::Creature),
                    count: Amount::Fixed(1),
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }
                .named("chosen"),
                Effect::put_onto_battlefield(Objects::named("chosen")),
            ]),
        )
        .with_text("When you do, you may put a creature card from your hand onto the battlefield."),
    )
}
