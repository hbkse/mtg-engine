use crate::ids::LUNK_ERRANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lunk Errant: Whenever this creature attacks alone, it gets +1/+1 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LUNK_ERRANT, "Lunk Errant", "{5}{R}", &["Giant", "Warrior"], 4, 4)
        .with_ability(
            Ability::triggered(
                Trigger::attacks_alone(ObjectFilter::attached_self()),
                vec![],
                Effect::seq(vec![
                    Effect::Pump {
                        what: Objects::This,
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(1),
                    },
                    Effect::gain_keyword(Objects::This, Keyword::Trample),
                ]),
            )
            .with_text("Whenever this creature attacks alone, it gets +1/+1 and gains trample until end of turn."),
        )
}
