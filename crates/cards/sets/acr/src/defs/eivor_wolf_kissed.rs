use crate::ids::EIVOR_WOLF_KISSED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Eivor, Wolf-Kissed: Trample, haste
// Whenever Eivor deals combat damage to a player, you mill that many cards. You may put a Saga card and/or a land card from among them onto the battlefield.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    let saga = || any().subtype("Saga");
    let land = || any().with_type(CardType::Land);
    CardDefinition::creature(EIVOR_WOLF_KISSED, "Eivor, Wolf-Kissed", "{3}{R}{G}{W}", &["Human", "Assassin", "Warrior"], 7, 6)
        .legendary()
        .with_keywords(&[Keyword::Trample, Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::EventAmount,
                    }
                    .named("milled"),
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Those(Objects::named("milled")),
                        filter: any().any_of(vec![saga(), land()]),
                        min: 0,
                        max: 2,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        // "A Saga card and/or a land card": at most one of
                        // each.
                        together: vec![Together::EachMatchesADifferent(vec![saga(), land()])],
                    },
                ]),
            )
            .with_text("Whenever Eivor deals combat damage to a player, you mill that many cards. You may put a Saga card and/or a land card from among them onto the battlefield."),
        )
}
