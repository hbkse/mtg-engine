use crate::helpers::*;
use crate::ids::SUNFORGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Sunforger: Equipped creature gets +4/+0.
// {R}{W}, Unattach this Equipment: Search your library for a red or white instant card with mana value 4 or less and cast that card without paying its mana cost. Then shuffle.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SUNFORGER, "Sunforger", "{3}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 4, 0))
        .with_ability(
            Ability::activated(
                vec![mana("{R}{W}"), Cost::Unattach(ObjectFilter::attached_self())],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Library,
                        filter: ObjectFilter::card_in_library()
                            .with_type(CardType::Instant)
                            .color(Color::Red)
                            .color(Color::White)
                            .max_mana_value(4),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Stay,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }.named("taken"),
                    Effect::CastIfAble {
less: 0,
                        what: Objects::named("taken"),
                        player: PlayerRef::Controller,
                        free: true,
                        optional: false,
                        exiled_instead_of_graveyard: false,
                        cost: None,
                        any_mana: false,
                        transformed: false,
                        face_down: false,
                        spell_max_mana_value: None,
                        spells: None,
                    },
                    Effect::Shuffle {
                        player: PlayerRef::Controller,
                    },
                ]),
            )
            .with_text("{R}{W}, Unattach this Equipment: Search your library for a red or white instant card with mana value 4 or less and cast that card without paying its mana cost. Then shuffle."),
        )
}
