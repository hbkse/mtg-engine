use crate::helpers::*;
use crate::ids::THE_FIFTEENTH_DOCTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// The Fifteenth Doctor: Whenever The Fifteenth Doctor enters or attacks, mill three cards. You may put an artifact card with mana value 2 or 3 from among them into your hand.
// The first nonartifact spell you cast each turn has improvise. (Your artifacts can help cast that spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
pub fn card() -> CardDefinition {
    let nonartifact = || ObjectFilter::spell().not_type(CardType::Artifact);
    CardDefinition::creature(THE_FIFTEENTH_DOCTOR, "The Fifteenth Doctor", "{2}{U}{R}", &["Time Lord", "Doctor"], 3, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(3),
                    }
                    .named("milled"),
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Artifact)
                            .min_mana_value(2)
                            .max_mana_value(3)
                            .among(Objects::named("milled")),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::ReturnToHand(Objects::named("chosen")),
                ]),
            )
            .with_text("Whenever The Fifteenth Doctor enters or attacks, mill three cards. You may put an artifact card with mana value 2 or 3 from among them into your hand."),
        )
        .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: nonartifact().nth_among_spells_this_turn(1, nonartifact()),
            ability: Box::new(Ability::improvise()),
        }))
}
