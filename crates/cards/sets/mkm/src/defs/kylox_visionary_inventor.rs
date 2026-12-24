use crate::ids::KYLOX_VISIONARY_INVENTOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Kylox, Visionary Inventor: Menace, ward {2}, haste
// Whenever Kylox attacks, sacrifice any number of other creatures, then exile the top X cards of your library, where X is their total power. You may cast any number of instant and/or sorcery spells from among the exiled cards without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KYLOX_VISIONARY_INVENTOR,
        "Kylox, Visionary Inventor",
        "{5}{U}{R}",
        &["Lizard", "Artificer"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::ward("{2}", 0))
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::choose_any_number(
                    PlayerRef::Controller,
                    ObjectFilter::creature().you_control().other(),
                ).named("chosen"),
                Effect::sacrifice(Objects::named("chosen")),
                // Rule 608.2h: their total power as they last existed.
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Aggregate {
                        over: Objects::named("chosen"),
                        what: Aggregate::TotalPowerAsLastExisted,
                    }),
                }).named("exiled"),
                Effect::CastAnyNumber {
                    what: Objects::Matching(
                        ObjectFilter::card_in_exile()
                            .among(Objects::named("exiled"))
                            .any_type(&[CardType::Instant, CardType::Sorcery]),
                    ),
                    free: true,
                    play_lands: false,
                    spells: None,
                    max_total_mana_value: None,
                    exiled_instead_of_graveyard: false,
                    max: None,
                },
            ]),
        )
        .with_text("Whenever Kylox attacks, sacrifice any number of other creatures, then exile the top X cards of your library, where X is their total power. You may cast any number of instant and/or sorcery spells from among the exiled cards without paying their mana costs."),
    )
}
