use crate::schema::{binary_packages, build_inputs, source_packages};
use diesel::backend::Backend;
use diesel::dsl::sql;
use diesel::expression::is_aggregate::No;
use diesel::expression::{AsExpression, ValidGrouping};
use diesel::query_builder::QueryFragment;
use diesel::sql_types::{Bool, Text};
use diesel::sqlite::Sqlite;
use diesel::{BoolExpressionMethods, BoxableExpression, Expression, SelectableExpression};
use diesel::{ExpressionMethods, SqliteExpressionMethods};
use rebuilderd_common::api::v1::{
    BinaryIdentityFilter, DashboardFilter, FreshnessFilter, OriginFilter, SourceIdentityFilter,
};

pub trait IntoSourceIdentityFilter<QS, DB>
where
    DB: Backend,
{
    type SqlType;

    type Output;

    fn into_filter<NameColumn, VersionColumn>(
        self,
        name_column: NameColumn,
        version_column: VersionColumn,
    ) -> Self::Output
    where
        NameColumn: SelectableExpression<QS>
            + Expression<SqlType = Text>
            + QueryFragment<DB>
            + ValidGrouping<(), IsAggregate = No>
            + ExpressionMethods
            + Send
            + 'static,
        VersionColumn: SelectableExpression<QS>
            + Expression<SqlType = Text>
            + QueryFragment<DB>
            + ValidGrouping<(), IsAggregate = No>
            + ExpressionMethods
            + Send
            + 'static;
}

impl<T: 'static> IntoSourceIdentityFilter<T, Sqlite> for SourceIdentityFilter {
    type SqlType = Bool;
    type Output = Box<dyn BoxableExpression<T, Sqlite, SqlType = Self::SqlType>>;

    fn into_filter<NameColumn, VersionColumn>(
        self,
        name_column: NameColumn,
        version_column: VersionColumn,
    ) -> Self::Output
    where
        NameColumn: SelectableExpression<T>
            + Expression<SqlType = Text>
            + QueryFragment<Sqlite>
            + ValidGrouping<(), IsAggregate = No>
            + ExpressionMethods
            + Send
            + 'static,
        VersionColumn: SelectableExpression<T>
            + Expression<SqlType = Text>
            + QueryFragment<Sqlite>
            + ValidGrouping<(), IsAggregate = No>
            + ExpressionMethods
            + Send
            + 'static,
    {
        let name_is: Self::Output = match self.name {
            Some(name) => Box::new(name_column.is(name)),
            None => Box::new(AsExpression::<Bool>::as_expression(true)),
        };

        let version_is: Self::Output = match self.version {
            Some(version) => Box::new(version_column.is(version)),
            None => Box::new(AsExpression::<Bool>::as_expression(true)),
        };

        Box::new(name_is.and(version_is))
    }
}

pub trait IntoBinaryIdentityFilter<QS, DB>
where
    DB: Backend,
{
    type SqlType;

    type Output;

    fn into_filter<NameColumn, VersionColumn, SourceNameColumn>(
        self,
        name_column: NameColumn,
        version_column: VersionColumn,
        source_name_column: SourceNameColumn,
    ) -> Self::Output
    where
        NameColumn: SelectableExpression<QS>
            + Expression<SqlType = Text>
            + QueryFragment<DB>
            + ValidGrouping<(), IsAggregate = No>
            + ExpressionMethods
            + Send
            + 'static,
        VersionColumn: SelectableExpression<QS>
            + Expression<SqlType = Text>
            + QueryFragment<DB>
            + ValidGrouping<(), IsAggregate = No>
            + ExpressionMethods
            + Send
            + 'static,
        SourceNameColumn: SelectableExpression<QS>
            + Expression<SqlType = Text>
            + QueryFragment<DB>
            + ValidGrouping<(), IsAggregate = No>
            + ExpressionMethods
            + Send
            + 'static;
}

impl<T: 'static> IntoBinaryIdentityFilter<T, Sqlite> for BinaryIdentityFilter {
    type SqlType = Bool;
    type Output = Box<dyn BoxableExpression<T, Sqlite, SqlType = Self::SqlType>>;

    fn into_filter<NameColumn, VersionColumn, SourceNameColumn>(
        self,
        name_column: NameColumn,
        version_column: VersionColumn,
        source_name_column: SourceNameColumn,
    ) -> Self::Output
    where
        NameColumn: SelectableExpression<T>
            + Expression<SqlType = Text>
            + QueryFragment<Sqlite>
            + ValidGrouping<(), IsAggregate = No>
            + ExpressionMethods
            + Send
            + 'static,
        VersionColumn: SelectableExpression<T>
            + Expression<SqlType = Text>
            + QueryFragment<Sqlite>
            + ValidGrouping<(), IsAggregate = No>
            + ExpressionMethods
            + Send
            + 'static,
        SourceNameColumn: SelectableExpression<T>
            + Expression<SqlType = Text>
            + QueryFragment<Sqlite>
            + ValidGrouping<(), IsAggregate = No>
            + ExpressionMethods
            + Send
            + 'static,
    {
        let name_is: Self::Output = match self.name {
            Some(name) => Box::new(name_column.is(name)),
            None => Box::new(AsExpression::<Bool>::as_expression(true)),
        };

        let version_is: Self::Output = match self.version {
            Some(version) => Box::new(version_column.is(version)),
            None => Box::new(AsExpression::<Bool>::as_expression(true)),
        };

        let source_name_is: Self::Output = match self.source_name {
            Some(source_name) => Box::new(source_name_column.is(source_name)),
            None => Box::new(AsExpression::<Bool>::as_expression(true)),
        };

        Box::new(name_is.and(version_is).and(source_name_is))
    }
}

pub trait IntoOriginFilter<QS, DB>
where
    DB: Backend,
{
    type SqlType;

    type Output;

    fn into_filter<ArchitectureColumn>(
        self,
        architecture_column: ArchitectureColumn,
    ) -> Self::Output
    where
        ArchitectureColumn: SelectableExpression<QS>
            + Expression<SqlType = Text>
            + QueryFragment<DB>
            + ValidGrouping<(), IsAggregate = No>
            + ExpressionMethods
            + Send
            + 'static;
}

impl<T: 'static> IntoOriginFilter<T, Sqlite> for OriginFilter
where
    source_packages::id: SelectableExpression<T>,
    source_packages::distribution: SelectableExpression<T>,
    source_packages::release: SelectableExpression<T>,
{
    type SqlType = Bool;

    type Output = Box<dyn BoxableExpression<T, Sqlite, SqlType = Self::SqlType>>;

    fn into_filter<ArchitectureColumn>(
        self,
        architecture_column: ArchitectureColumn,
    ) -> Self::Output
    where
        ArchitectureColumn: SelectableExpression<T>
            + Expression<SqlType = Text>
            + QueryFragment<Sqlite>
            + ValidGrouping<(), IsAggregate = No>
            + ExpressionMethods
            + Send
            + SqliteExpressionMethods
            + 'static,
    {
        let distribution_is: Self::Output = match self.distribution {
            Some(distribution) => Box::new(source_packages::distribution.is(distribution)),
            None => Box::new(AsExpression::<Bool>::as_expression(true)),
        };

        let release_is: Self::Output = match self.release {
            Some(release) => Box::new(source_packages::release.is(release)),
            None => Box::new(AsExpression::<Bool>::as_expression(true)),
        };

        // This is only correct when using OriginFilter for source packages,
        // when filtering for binary packages, additionally apply
        // binary_component_filter to match the binary package's own component
        let component_is: Self::Output = match self.component {
            Some(component) => Box::new(
                sql::<Bool>(
                    "EXISTS (SELECT 1 FROM binary_packages \
                     WHERE binary_packages.source_package_id = source_packages.id \
                     AND binary_packages.component = ",
                )
                .bind::<Text, _>(component)
                .sql(")"),
            ),
            None => Box::new(AsExpression::<Bool>::as_expression(true)),
        };

        let architecture_is: Self::Output = match self.architecture {
            Some(architecture) => Box::new(architecture_column.is(architecture)),
            None => Box::new(AsExpression::<Bool>::as_expression(true)),
        };

        Box::new(
            distribution_is
                .and(release_is)
                .and(component_is)
                .and(architecture_is),
        )
    }
}

pub trait IntoFreshnessFilter<QS, DB>
where
    DB: Backend,
{
    type SqlType;

    type Output;

    fn into_filter<SeenInLastSyncColumn>(
        self,
        seen_in_last_sync_column: SeenInLastSyncColumn,
    ) -> Self::Output
    where
        SeenInLastSyncColumn: SelectableExpression<QS>
            + Expression<SqlType = Bool>
            + QueryFragment<DB>
            + ValidGrouping<(), IsAggregate = No>
            + ExpressionMethods
            + Send
            + 'static;
}

impl<T: 'static> IntoFreshnessFilter<T, Sqlite> for FreshnessFilter
where
    source_packages::seen_in_last_sync: SelectableExpression<T>,
{
    type SqlType = Bool;

    type Output = Box<dyn BoxableExpression<T, Sqlite, SqlType = Self::SqlType>>;

    fn into_filter<SeenInLastSyncColumn>(
        self,
        seen_in_last_sync_column: SeenInLastSyncColumn,
    ) -> Self::Output
    where
        SeenInLastSyncColumn: SelectableExpression<T>
            + Expression<SqlType = Bool>
            + QueryFragment<Sqlite>
            + ValidGrouping<(), IsAggregate = No>
            + ExpressionMethods
            + Send
            + SqliteExpressionMethods
            + 'static,
    {
        match self.seen_only {
            Some(seen_only) => Box::new(seen_in_last_sync_column.is(seen_only)),
            None => Box::new(AsExpression::<Bool>::as_expression(true)),
        }
    }
}

/// Matches binary packages by their own component. The component check of
/// [`IntoOriginFilter`] only asks whether the source package has any binary
/// package with that component, which lets through every binary package of a
/// source package whose binary packages span several components.
pub fn binary_component_filter<T: 'static>(
    component: Option<String>,
) -> Box<dyn BoxableExpression<T, Sqlite, SqlType = Bool>>
where
    binary_packages::component: SelectableExpression<T>,
{
    match component {
        Some(component) => Box::new(binary_packages::component.is(component)),
        None => Box::new(AsExpression::<Bool>::as_expression(true)),
    }
}

pub trait IntoDashboardFilter<QS, DB>
where
    DB: Backend,
{
    type SqlType;

    type Output;

    fn into_filter(self) -> Self::Output;
}

impl<T: 'static> IntoDashboardFilter<T, Sqlite> for DashboardFilter
where
    build_inputs::architecture: SelectableExpression<T>,
{
    type SqlType = Bool;

    type Output = Box<dyn BoxableExpression<T, Sqlite, SqlType = Self::SqlType>>;

    fn into_filter(self) -> Self::Output {
        let source_filter: Self::Output = Box::new(
            sql::<Bool>(
                "EXISTS (SELECT 1 FROM source_packages \
             WHERE source_packages.id = build_inputs.source_package_id \
             AND source_packages.distribution = ",
            )
            .bind::<Text, _>(self.distribution)
            .sql(" AND source_packages.release = ")
            .bind::<Text, _>(self.release)
            .sql(")"),
        );

        let binary_filter: Self::Output = match self.component {
            Some(component) => Box::new(
                sql::<Bool>(
                    "EXISTS (SELECT 1 FROM binary_packages \
                     WHERE binary_packages.build_input_id = build_inputs.id \
                     AND binary_packages.seen_in_last_sync \
                     AND binary_packages.component = ",
                )
                .bind::<Text, _>(component)
                .sql(")"),
            ),
            None => Box::new(sql::<Bool>(
                "EXISTS (SELECT 1 FROM binary_packages \
                 WHERE binary_packages.build_input_id = build_inputs.id \
                 AND binary_packages.seen_in_last_sync)",
            )),
        };

        Box::new(
            source_filter
                .and(binary_filter)
                .and(build_inputs::architecture.is(self.architecture)),
        )
    }
}
