use crate::helpers::*;
use crate::ids::WINOTA_JOINER_OF_FORCES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Winota, Joiner of Forces: Whenever a non-Human creature you control attacks, look at the top six cards of your library. You may put a Human creature card from among them onto the battlefield tapped and attacking. It gains indestructible until end of turn. Put the rest of the cards on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WINOTA_JOINER_OF_FORCES, "Winota, Joiner of Forces", "{2}{R}{W}", &["Human", "Warrior"], 4, 4)
    .legendary()
    .with_ability(Ability::triggered(
        Trigger::attacks(creatures_you_control().not_subtype("Human")),
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(6),
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature).subtype("Human"),
                min: 0,
                max: 1,
                destination: CardDestination::BattlefieldTapped,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            }.named("taken"),
            // Only if a Human was put onto the battlefield (the rest went to the bottom).
            Effect::when(
                Condition::Matches {
                    what: Objects::named("taken"),
                    filter: ObjectFilter::creature(),
                },
                Effect::seq(vec![
                    Effect::PutIntoCombatAttacking(Objects::named("taken")),
                    Effect::gain_keyword(Objects::named("taken"), Keyword::Indestructible),
                ]),
            ),
        ]),
    )
    .with_text("Whenever a non-Human creature you control attacks, look at the top six cards of your library. You may put a Human creature card from among them onto the battlefield tapped and attacking. It gains indestructible until end of turn. Put the rest of the cards on the bottom of your library in a random order."))
}
