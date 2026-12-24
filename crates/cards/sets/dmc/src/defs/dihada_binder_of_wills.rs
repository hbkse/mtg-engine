use crate::helpers::*;
use crate::ids::DIHADA_BINDER_OF_WILLS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dihada, Binder of Wills: +2: Up to one target legendary creature gains vigilance, lifelink, and indestructible until your next turn.
// −3: Reveal the top four cards of your library. Put any number of legendary cards from among them into your hand and the rest into your graveyard. Create a Treasure token for each card put into your graveyard this way.
// −11: Gain control of all nonland permanents until end of turn. Untap them. They gain haste until end of turn.
// Dihada, Binder of Wills can be your commander.
// "Can be your commander" (rule 903.3) is deck construction: nothing to play.
pub fn card() -> CardDefinition {
    let nonland = || Objects::Matching(nonland_permanent());
    CardDefinition::planeswalker(DIHADA_BINDER_OF_WILLS, "Dihada, Binder of Wills", "{1}{R}{W}{B}", "Dihada", 5)
        .legendary()
        .with_ability(
            Ability::loyalty(
                2,
                vec![TargetSpec::object(
                    ObjectFilter::creature().supertype(Supertype::Legendary),
                )
                .optional()],
                Effect::UntilYourNextTurn(Box::new(Effect::seq(vec![
                    Effect::gain_keyword(Objects::Target(0), Keyword::Vigilance),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
                ]))),
            )
            .with_text("+2: Up to one target legendary creature gains vigilance, lifelink, and indestructible until your next turn."),
        )
        .with_ability(
            Ability::loyalty(
                -3,
                vec![],
                Effect::seq(vec![
                    Effect::reveal_top(Amount::Fixed(4)),
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibrary(4),
                        filter: ObjectFilter::card_in_library().supertype(Supertype::Legendary),
                        min: 0,
                        max: u32::MAX,
                        destination: CardDestination::Hand,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }
                    .named("kept"),
                    // The rest: the revealed cards still on top.
                    Effect::PutIntoGraveyard(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Minus(
                            Box::new(Amount::Fixed(4)),
                            Box::new(Amount::named("kept")),
                        )),
                    })
                    .named("rest"),
                    // Only those that did go to the graveyard (614.6).
                    Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("dmu", token_ids::TREASURE),
                        count(
                            ObjectFilter::card_in_graveyard()
                                .you_own()
                                .among(Objects::named("rest")),
                        ),
                    ),
                ]),
            )
            .with_text("−3: Reveal the top four cards of your library. Put any number of legendary cards from among them into your hand and the rest into your graveyard. Create a Treasure token for each card put into your graveyard this way."),
        )
        .with_ability(
            Ability::loyalty(
                -11,
                vec![],
                Effect::seq(vec![
                    // "Them": the permanents it applied to (611.2c).
                    Effect::call("them", nonland()),
                    Effect::GainControl {
                        what: Objects::named("them"),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    },
                    Effect::Untap(Objects::named("them")),
                    Effect::gain_keyword(Objects::named("them"), Keyword::Haste),
                ]),
            )
            .with_text("−11: Gain control of all nonland permanents until end of turn. Untap them. They gain haste until end of turn."),
        )
}
