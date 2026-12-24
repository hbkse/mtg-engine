use crate::ids::HAZORETS_UNDYING_FURY;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Hazoret's Undying Fury: Shuffle your library, then exile the top four cards. You may cast any number of spells with mana value 5 or less from among them without paying their mana costs. Lands you control don't untap during your next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HAZORETS_UNDYING_FURY, "Hazoret's Undying Fury", "{4}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Shuffle {
                player: PlayerRef::Controller,
            },
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(4)),
            })
            .named("exiled"),
            Effect::cast_any_number(Objects::named("exiled"), true)
                .casting_spells(ObjectFilter::spell().max_mana_value(5)),
            // Rule 611.2c: a rule change, so it covers lands that arrive later.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::ThroughNextUntapStep(Some(PlayerRef::Controller)),
                effect: Box::new(Effect::player_gets(
                    PlayerRef::Controller,
                    StaticAbility::Restriction {
                        filter: ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                        restriction: Restriction::DoesntUntap,
                    },
                )),
            },
        ]),
    )
}
